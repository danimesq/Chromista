use std::cell::RefCell;
use std::rc::Rc;
use std::time::Duration;

use adw::prelude::*;
use gtk4 as gtk;
use gtk::prelude::*;

use chromista::gtk::{GtkTheme, GtkThemeWatch};
use chromista::OmarchyProvider;

fn main() {
    let provider = OmarchyProvider::discover().unwrap_or_else(|| {
        eprintln!("Chromista: no Omarchy colors.toml was found in XDG state/config directories");
        std::process::exit(1);
    });

    let application = adw::Application::builder()
        .application_id("dev.chromista.GtkLiveExample")
        .build();

    // Keep both the GTK providers and the GLib watch source alive for the
    // lifetime of the application window.
    let theme_state: Rc<RefCell<Option<(GtkTheme, GtkThemeWatch)>>> =
        Rc::new(RefCell::new(None));
    let state_for_activate = Rc::clone(&theme_state);

    application.connect_activate(move |application| {
        if let Some(window) = application.active_window() {
            window.present();
            return;
        }

        let theme = GtkTheme::install_omarchy(&provider)
            .expect("could not install the active Omarchy theme");
        let watch = theme
            .follow_omarchy(provider.clone(), Duration::from_secs(2))
            .expect("could not watch the Omarchy theme");

        *state_for_activate.borrow_mut() = Some((theme, watch));

        let display = gtk::gdk::Display::default().expect("GTK has no default display");
        let application_css = gtk::CssProvider::new();
        application_css.load_from_string(
            r#"
            .chromista-root {
                background-color: @window_bg_color;
                color: @window_fg_color;
            }
            .chromista-card {
                background-color: @card_bg_color;
                color: @card_fg_color;
                border-radius: 18px;
                padding: 28px;
            }
            .chromista-title {
                color: @accent_color;
                font-size: 26px;
                font-weight: 800;
            }
            "#,
        );
        gtk::style_context_add_provider_for_display(
            &display,
            &application_css,
            gtk::STYLE_PROVIDER_PRIORITY_APPLICATION + 2,
        );

        let root = gtk::Box::new(gtk::Orientation::Vertical, 20);
        root.set_margin_top(32);
        root.set_margin_bottom(32);
        root.set_margin_start(32);
        root.set_margin_end(32);
        root.add_css_class("chromista-root");

        let card = gtk::Box::new(gtk::Orientation::Vertical, 14);
        card.set_halign(gtk::Align::Center);
        card.set_valign(gtk::Align::Center);
        card.add_css_class("chromista-card");

        let title = gtk::Label::new(Some("Chromista"));
        title.add_css_class("chromista-title");

        let subtitle = gtk::Label::new(Some(
            "This GTK4/libadwaita interface follows the active Omarchy palette.",
        ));
        subtitle.set_wrap(true);
        subtitle.set_justify(gtk::Justification::Center);

        let hint = gtk::Label::new(Some(
            "Switch your Omarchy theme. This window should change without restarting.",
        ));
        hint.set_wrap(true);
        hint.set_justify(gtk::Justification::Center);
        hint.add_css_class("dim-label");

        card.append(&title);
        card.append(&subtitle);
        card.append(&hint);
        root.append(&card);

        let window = adw::ApplicationWindow::builder()
            .application(application)
            .title("Chromista GTK live theme")
            .default_width(620)
            .default_height(360)
            .build();
        window.set_content(Some(&root));
        window.present();
    });

    application.run();
}
