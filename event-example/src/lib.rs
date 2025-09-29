use samp::prelude::*; // export most useful types
use samp::{native, event, initialize_plugin}; // codegen macros

struct Plugin;

impl SampPlugin for Plugin {
    // this function executed when samp server loads your plugin
    fn on_load(&self) {
        println!("Plugin is loaded.");
    }
}

impl Plugin {
    #[native(name = "TestNative")]
    fn my_native(&self, _amx: &Amx, text: AmxString) -> AmxResult<bool> {
        let text = text.to_string(); // convert amx string into rust string
        println!("rust plugin: {}", text);

        Ok(true)
    }

    // Event for OnPlayerSpawn
    #[event(name = "OnPlayerSpawn")]
    fn on_spawn(&self, _amx: &Amx, player_id: i32) -> AmxResult<i32> {
        println!("on_spawn with playerid {}", player_id);
        Ok(1)
    }

    // Event for OnPlayerConnect
    #[event(name = "OnPlayerConnect")]
    fn on_connect(&self, _amx: &Amx, player_id: i32) -> AmxResult<i32> {
        println!("on_connect with playerid {}", player_id);
        Ok(1)
    }

    // Event for OnPlayerDisconnect
    #[event(name = "OnPlayerDisconnect")]
    fn on_disconnect(&self, _amx: &Amx, player_id: i32, reason: i32) -> AmxResult<i32> {
        println!("on_disconnect with playerid {} reason {}", player_id, reason);
        Ok(1)
    }
}

initialize_plugin!(
    natives: [Plugin::my_native],
    events: [Plugin::on_spawn, Plugin::on_connect, Plugin::on_disconnect],
    {
        let plugin = Plugin; // create a plugin object
        return plugin; // return the plugin into runtime
    }
)