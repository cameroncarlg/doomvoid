use bevy::prelude::*;

fn main() {
    let mut app = App::new();

    // Client: full rendering, windowing, audio, input
    #[cfg(feature = "client")]
    app.add_plugins(DefaultPlugins);

    // Server: bare minimum — scheduler, time, ECS, transforms
    #[cfg(not(feature = "client"))]
    app.add_plugins(MinimalPlugins);

    // Game logic plugins go here — shared between server and client
    // app.add_plugins(GamePlugin);

    app.run();
}
