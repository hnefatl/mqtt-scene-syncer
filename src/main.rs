use std::time::Duration;

use rumqttc::{AsyncClient, Event, Incoming, MqttOptions, Outgoing, QoS};

mod args;
use args::*;
mod scenes;
use scenes::{SceneAddCommand, ScenesFile};

const ARGS_FILE: &'static str = "args.toml";
const SCENES_FILE: &'static str = "scenes.toml";

type PublishID = u16;

#[tokio::main]
async fn main() {
    if let Err(e) = _main().await {
        println!("Error: {}", e)
    }
}

async fn _main() -> anyhow::Result<()> {
    let args = Args::parse_with_file_defaults(ARGS_FILE)?;
    let scene_file: ScenesFile = toml::from_str(&std::fs::read_to_string(SCENES_FILE)?)?;

    let mut options = MqttOptions::new("mqtt-scene-syncer", args.host, args.port);
    options.set_credentials(args.username, args.password);
    let (client, mut event_loop) = AsyncClient::new(options, 256);

    // To receive error messages?
    // TODO: Doesn't actually seem to work.
    client
        .subscribe("zigbee2mqtt/bridge/logging", QoS::AtLeastOnce)
        .await?;

    let mut sync_publish = async |topic: &str, payload: &str| -> anyhow::Result<()> {
        if args.dry_run {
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

    for group in scene_file.groups {
        let topic = format!("zigbee2mqtt/{}/set", group.name);

        let wipe_payload = "{\"scene_remove_all\": \"\"}";
        sync_publish(&topic, wipe_payload).await?;
        tokio::time::sleep(Duration::from_secs(1)).await;

        for scene in group.scenes {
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
        let e = event_loop.poll().await?;
        println!("{:?}", e);
        if let Event::Outgoing(Outgoing::Publish(id)) = e {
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
        let e = event_loop.poll().await?;
        println!("{:?}", e);
        if let Event::Incoming(Incoming::PubAck(ack)) = e
            && ack.pkid == id
        {
            return Ok(());
        }
    }
}
