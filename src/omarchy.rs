use std::fmt;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError, Sender, TryRecvError};
use std::thread::{self, JoinHandle};
use std::time::Duration;

use crate::{Theme, ThemeError};

/// Locate the active Omarchy palette and monitor it for changes.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct OmarchyProvider {
    path: PathBuf,
}

impl OmarchyProvider {
    /// Build a provider for an explicit palette path.
    pub fn at(path: impl Into<PathBuf>) -> Self {
        Self { path: path.into() }
    }

    /// Find the active Omarchy palette using XDG state/config directories.
    ///
    /// The state directory is checked first, followed by the config directory,
    /// matching the lookup order used by Omarchy Media Writer.
    pub fn discover() -> Option<Self> {
        Self::candidate_paths()
            .into_iter()
            .find(|path| path.is_file())
            .map(Self::at)
    }

    /// Return the paths checked by discover().
    pub fn candidate_paths() -> Vec<PathBuf> {
        [
            dirs::state_dir().map(|directory| {
                directory.join("omarchy/current/theme/colors.toml")
            }),
            dirs::config_dir().map(|directory| {
                directory.join("omarchy/current/theme/colors.toml")
            }),
        ]
        .into_iter()
        .flatten()
        .collect()
    }

    /// Return the palette file path used by this provider.
    pub fn path(&self) -> &Path {
        &self.path
    }

    /// Read and parse the current palette.
    pub fn load(&self) -> Result<Theme, ThemeLoadError> {
        let source = std::fs::read_to_string(&self.path).map_err(|error| {
            ThemeLoadError::Read {
                path: self.path.clone(),
                message: error.to_string(),
            }
        })?;

        Theme::from_omarchy_toml(&source).map_err(|error| ThemeLoadError::Parse {
            path: self.path.clone(),
            source: error,
        })
    }

    /// Watch for palette changes.
    ///
    /// The watcher polls because Omarchy replaces its active theme directory
    /// during a switch. This can bypass filesystem monitors attached to the
    /// previous file or symlink. The first event contains the initial palette.
    pub fn watch(&self, interval: Duration) -> Result<OmarchyWatcher, ThemeWatchError> {
        let path = self.path.clone();
        let interval = interval.max(Duration::from_millis(100));
        let (event_sender, events) = mpsc::channel();
        let (stop_sender, stop_receiver) = mpsc::channel();

        let worker = thread::Builder::new()
            .name("chromista-omarchy-watch".into())
            .spawn(move || {
                let mut previous_source: Option<String> = None;
                let mut previous_error: Option<String> = None;

                loop {
                    match std::fs::read_to_string(&path) {
                        Ok(source) if previous_source.as_deref() != Some(source.as_str()) => {
                            match Theme::from_omarchy_toml(&source) {
                                Ok(theme) => {
                                    previous_source = Some(source);
                                    previous_error = None;

                                    if event_sender.send(ThemeEvent::Changed(theme)).is_err() {
                                        break;
                                    }
                                }
                                Err(error) => {
                                    let event = ThemeLoadError::Parse {
                                        path: path.clone(),
                                        source: error,
                                    };
                                    let message = event.to_string();
                                    previous_source = Some(source);

                                    if previous_error.as_deref() != Some(message.as_str()) {
                                        previous_error = Some(message);
                                        if event_sender.send(ThemeEvent::Error(event)).is_err() {
                                            break;
                                        }
                                    }
                                }
                            }
                        }
                        Ok(_) => {}
                        Err(error) => {
                            let event = ThemeLoadError::Read {
                                path: path.clone(),
                                message: error.to_string(),
                            };
                            let message = event.to_string();

                            if previous_error.as_deref() != Some(message.as_str()) {
                                previous_error = Some(message);
                                if event_sender.send(ThemeEvent::Error(event)).is_err() {
                                    break;
                                }
                            }
                        }
                    }

                    match stop_receiver.recv_timeout(interval) {
                        Ok(()) | Err(RecvTimeoutError::Disconnected) => break,
                        Err(RecvTimeoutError::Timeout) => {}
                    }
                }
            })
            .map_err(|error| ThemeWatchError(error.to_string()))?;

        Ok(OmarchyWatcher {
            events,
            stop: Some(stop_sender),
            worker: Some(worker),
        })
    }
}

impl crate::ThemeProvider for OmarchyProvider {
    type Error = ThemeLoadError;

    fn load_theme(&self) -> Result<Theme, Self::Error> {
        self.load()
    }
}

/// An update emitted by an OmarchyWatcher.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ThemeEvent {
    /// A valid initial palette or a newly observed palette.
    Changed(Theme),
    /// The palette could not currently be read or parsed.
    Error(ThemeLoadError),
}

/// Errors while loading an Omarchy palette from disk.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ThemeLoadError {
    Read {
        path: PathBuf,
        message: String,
    },
    Parse {
        path: PathBuf,
        source: ThemeError,
    },
}

impl fmt::Display for ThemeLoadError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Read { path, message } => {
                write!(formatter, "could not read {}: {message}", path.display())
            }
            Self::Parse { path, source } => {
                write!(formatter, "could not parse {}: {source}", path.display())
            }
        }
    }
}

impl std::error::Error for ThemeLoadError {}

/// An active background palette watcher.
///
/// Dropping this value asks its worker thread to stop and joins it.
pub struct OmarchyWatcher {
    events: Receiver<ThemeEvent>,
    stop: Option<Sender<()>>,
    worker: Option<JoinHandle<()>>,
}

impl OmarchyWatcher {
    /// Wait for the next theme event.
    pub fn recv_timeout(
        &self,
        timeout: Duration,
    ) -> Result<ThemeEvent, RecvTimeoutError> {
        self.events.recv_timeout(timeout)
    }

    /// Check for a theme event without blocking.
    pub fn try_recv(&self) -> Result<ThemeEvent, TryRecvError> {
        self.events.try_recv()
    }
}

impl Drop for OmarchyWatcher {
    fn drop(&mut self) {
        if let Some(stop) = self.stop.take() {
            let _ = stop.send(());
        }

        if let Some(worker) = self.worker.take() {
            let _ = worker.join();
        }
    }
}

/// Failure to start the background watcher.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ThemeWatchError(String);

impl fmt::Display for ThemeWatchError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "could not start theme watcher: {}", self.0)
    }
}

impl std::error::Error for ThemeWatchError {}
