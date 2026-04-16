//! Land of Neex — binary entry point.
//!
//! Phase 1 content: boot Bevy 0.18 with `DefaultPlugins` and open a window.
//! Real gameplay wiring (NeexEnginePlugins, CLI args, install path override)
//! lands in later phases.

use bevy::prelude::*;
use bevy::window::{Window, WindowPlugin};

fn main() {
    App::new()
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "Land of Neex".to_string(),
                // Bevy 0.18 changed WindowResolution::From to integer pixel sizes.
                resolution: (1280u32, 800u32).into(),
                ..default()
            }),
            ..default()
        }))
        .run();
}

#[cfg(test)]
mod tests {
    //! Binary crate smoke test. Keeps Phase 1's "one trivial test per crate"
    //! invariant (D-04) consistent even for the binary.

    #[test]
    fn main_symbol_reachable() {
        // Don't actually call main() — it would try to open a window.
        // Presence of the symbol + successful compilation is the test.
        let _ = super::main as fn();
    }
}
