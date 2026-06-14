use gtk4::prelude::*;
use gtk4::{Application, ApplicationWindow, Label};
use gtk4_layer_shell::{Edge, Layer, LayerShell};

fn main() {
    let app = Application::builder()
        .application_id("com.example.WaylandPanel")
        .build();

    app.connect_activate(|app| {
        let window = ApplicationWindow::builder()
            .application(app)
            .title("Wayland Panel")
            // A default height, width is determined by anchors
            .default_height(40)
            .build();

        // 1. Initialize Wayland layer shell semantics
        window.init_layer_shell();

        // 2. Set the layer (Background, Bottom, Top, Overlay)
        window.set_layer(Layer::Top);

        // 3. Anchor to the top, left, and right edges to span the screen
        window.set_anchor(Edge::Top, true);
        window.set_anchor(Edge::Left, true);
        window.set_anchor(Edge::Right, true);
        window.set_anchor(Edge::Bottom, false);

        // 4. Instruct the compositor to reserve space for this panel
        window.auto_exclusive_zone_enable();

        // 5. Add a basic UI element
        let label = Label::new(Some("Wayland Panel"));
        window.set_child(Some(&label));

        window.present();
    });

    app.run();
}
