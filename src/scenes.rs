use serde::{Deserialize, Serialize};

#[derive(Deserialize, Debug)]
pub struct ScenesFile {
    #[serde(alias = "group")]
    pub groups: Vec<Group>,
}
#[derive(Deserialize, Debug)]
pub struct Group {
    pub name: String,
    #[serde(alias = "scene")]
    pub scenes: Vec<Scene>,
}
#[derive(Deserialize, Serialize, Debug)]
/// A `scene_add` payload as described by https://www.zigbee2mqtt.io/guide/usage/scenes.html#scene-add
/// This doubles as the input config.
pub struct Scene {
    #[serde(rename(serialize = "ID"))]
    pub id: u16,
    pub name: String,
    #[serde(default = "default_transition")]
    pub transition: f32,
    #[serde(default)]
    pub state: OnOff,
    pub brightness: u8,
    pub color: Colour,
}

const fn default_transition() -> f32 {
    0.5
}

#[derive(Deserialize, Serialize, Debug)]
pub enum OnOff {
    ON,
    OFF,
}
impl Default for OnOff {
    fn default() -> Self {
        Self::ON
    }
}

#[derive(Deserialize, Serialize, Debug)]
#[serde(untagged)]
pub enum Colour {
    HSV { hue: u8, saturation: u8 },
    XY { x: f32, y: f32 },
    Hex(String),
}

#[derive(Serialize, Debug)]
/// A `scene_add` command as described by https://www.zigbee2mqtt.io/guide/usage/scenes.html.
pub struct SceneAddCommand {
    #[serde(rename(serialize = "scene_add"))]
    pub scene: Scene,
}
