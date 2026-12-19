use std::{collections::HashSet, sync::LazyLock, time::Duration};

use log::{error, info};
use rumqttc::{AsyncClient, Event, Incoming, MqttOptions, Outgoing, QoS};

mod args;
use args::*;
mod scenes;
use scenes::{SceneAddCommand, ScenesFile};

const ARGS_FILE: &'static str = "args.yaml";
const SCENES_FILE: &'static str = "scenes.yaml";

const ARGS: LazyLock<Args> = LazyLock::new(|| match Args::parse_with_file_defaults(ARGS_FILE) {
    Ok(args) => return args,
    Err(e) => {
        error!("{}", e);
        panic!("{}", e);
    }
});

type PublishID = u16;

#[tokio::main]
async fn main() {
    env_logger::init_from_env(env_logger::Env::new().default_filter_or("INFO"));
    if let Err(e) = _main().await {
        error!("Error: {}", e);
    }
}

async fn _main() -> anyhow::Result<()> {
    let scene_file: ScenesFile = serde_yaml_ng::from_str(&std::fs::read_to_string(SCENES_FILE)?)?;

    let mut options = MqttOptions::new("mqtt-scene-syncer", &ARGS.host, ARGS.port);
    options.set_credentials(&ARGS.username, &ARGS.password);
    let (client, mut event_loop) = AsyncClient::new(options, 256);

    // To receive error messages?
    // TODO: Doesn't actually seem to work.
    client
        .subscribe("zigbee2mqtt/bridge/logging", QoS::AtLeastOnce)
        .await?;

    let mut sync_publish = async |topic: &str, payload: &str| -> anyhow::Result<()> {
        if ARGS.dry_run {
            println!("[dry run] Sending {}: {}", topic, payload);
            return Ok(());
        }
        println!("Sending {}: {}", topic, payload);
        client
            .publish(topic, QoS::AtLeastOnce, false, payload)
            .await?;
        let id = pump_until_publish(&mut event_loop).await?;
        pump_until_ack(&mut event_loop, id).await?;
        Ok(())
    };

    // This is racy, but can't find a way to confirm end device received message, only broker.
    for group in &scene_file.groups {
        let wipe_payload = "{\"scene_remove_all\": \"\"}";
        sync_publish(&group.zigbee_topic_set(), wipe_payload).await?;
    }
        tokio::time::sleep(Duration::from_secs(1)).await;

    for group in scene_file.groups {
        let topic = group.zigbee_topic_set();
        let mut used_scene_ids = HashSet::new();
        for scene in &group.scenes {
            if let Some(id) = scene.id {
                used_scene_ids.insert(id);
            }
        }

        let mut default_scene_id = 0;
        for mut scene in group.scenes {
            if scene.id.is_none() {
                while used_scene_ids.contains(&default_scene_id) {
                    default_scene_id += 1;
                }
                scene.id = Some(default_scene_id);
                used_scene_ids.insert(default_scene_id);
            }
            let command = SceneAddCommand { scene };
            let payload = serde_json::to_string(&command)?;
            sync_publish(&topic, &payload).await?;
        }
    }

    tokio::time::sleep(Duration::from_secs(1)).await;

    Ok(())
}

/// Pump the event loop until we see a publish ID.
async fn pump_until_publish(
    event_loop: &mut rumqttc::EventLoop,
) -> Result<PublishID, rumqttc::ConnectionError> {
    loop {
        if let Event::Outgoing(Outgoing::Publish(id)) = log_mqtt(event_loop.poll().await?) {
            return Ok(id);
        }
    }
}

/// Pump the event loop until we see an ack for a publish ID.
async fn pump_until_ack(
    event_loop: &mut rumqttc::EventLoop,
    id: PublishID,
) -> Result<(), rumqttc::ConnectionError> {
    loop {
        if let Event::Incoming(Incoming::PubAck(ack)) = log_mqtt(event_loop.poll().await?)
            && ack.pkid == id
        {
            return Ok(());
        }
    }
}

fn log_mqtt<V: std::fmt::Debug>(v: V) -> V {
    if ARGS.log_mqtt {
        info!("{:?}", v)
    }
    v
}
