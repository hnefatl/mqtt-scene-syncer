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
impl Group {
    pub fn zigbee_topic_set(&self) -> String {
        format!("zigbee2mqtt/{}/set", self.name)
    }
}

#[derive(Deserialize, Serialize, Debug)]
/// A `scene_add` payload as described by https://www.zigbee2mqtt.io/guide/usage/scenes.html#scene-add
/// This doubles as the input config.
pub struct Scene {
    #[serde(rename(serialize = "ID"), default, serialize_with = "serialise_id")]
    /// The scene ID. This can be omitted when deserialising (defaults to None), but
    /// must be set to Some when serialising (since it's expected by the lights).
    pub id: Option<u16>,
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

fn serialise_id<S: serde::Serializer>(v: &Option<u16>, s: S) -> Result<S::Ok, S::Error> {
    match v {
        Some(v) => v.serialize(s),
        None => Err(serde::ser::Error::custom(
            "Serialising empty ID, should've been populated: programmer error?",
        )),
    }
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
pub struct Colour {
    x: f32,
    y: f32,
}

#[derive(Serialize, Debug)]
/// A `scene_add` command as described by https://www.zigbee2mqtt.io/guide/usage/scenes.html.
pub struct SceneAddCommand {
    #[serde(rename(serialize = "scene_add"))]
    pub scene: Scene,
}
