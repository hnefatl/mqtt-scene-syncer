# MQTT Scene Syncer

A Zigbee2MQTT [Scene](https://www.zigbee2mqtt.io/guide/usage/scenes.html) syncer for (at least) my Phillips Hue bulb groups.

## Why

Because I got tired of tweaking values in the Zigbee2MQTT web UI, and wanted a config I could version control.

Unfortunately it looks like reading the scene data off the bulbs requires some complicated calls to clusters per bulb, so there's no diff: this just wipes all scenes then sets the new scenes.

## How

1.  Express scenes as YAML (`scenes.yaml`):

    ```yaml
    group:
      - name: living_room_lights
        scene:
          - name: bright
            brightness: 254
            color:
              x: 0.445
              y: 0.4067
          - name: dim
            brightness: 50
            color:
              x: 0.599
              y: 0.366
    ```

1.  Provide arguments using any combination of flags (`--host=warthog.local`), environment variables(`HOST=warthog.local`), or config file (`args.yaml` in the working directory):

    ```yaml
    host: warthog.local
    port: 1883
    username: bms
    password-file: secrets/password
    ```

    See [`args.rs`](/src/args.rs) for the available arguments.

    Sensitive arguments (`--password-file`) require passing the path to a file which contains the actual value for the flag.

1.  Push the configured scenes to the configured groups:

    ```sh
    $ cargo run
    Sending zigbee2mqtt/living_room_lights/set: {"scene_remove_all": ""}
    Sending zigbee2mqtt/living_room_lights/set: {"scene_add":{"ID":0,"name":"bright","transition":0.5,"state":"ON","brightness":254,"color":{"x":0.445,"y":0.4067}}}
    Sending zigbee2mqtt/living_room_lights/set: {"scene_add":{"ID":1,"name":"dim","transition":0.5,"state":"ON","brightness":50,"color":{"x":0.599,"y":0.366}}}
    ...

    # Or with nix:
    $ nix run
    ...
    ```

## Race Condition

Afaict there isn't an easy way to verify the bulbs/groups actually received the messages, just that the broker did. So this uses some sleeping to give bulbs a chance to receive the "clear" message before the "write" messages. But this could race, causing missing scenes.
