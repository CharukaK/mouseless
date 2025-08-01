use gtk::{Application, glib};
use gtk::{ApplicationWindow, prelude::*};

const APP_ID: &str = "org.gtk_rs.Mouseless1";

fn main() -> glib::ExitCode {
    let app = Application::builder().application_id(APP_ID).build();

    app.connect_activate(build_ui);

    app.run()
}

fn build_ui(app: &Application) {
    let window = ApplicationWindow::builder()
        .application(app)
        .title("What am I doing with my life man?")
        .build();

    window.present();
}
