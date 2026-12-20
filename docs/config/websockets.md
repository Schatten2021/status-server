Websocket configuration
-----------------------
| field | type | description |
|-|-|-|
| path | String | The path where the Websockets are reachable. **MIND THE LEADING '/'!** |
| filter | [Filter](filter.md) | Filters the messages sent via the WebSockets |

# Note
The socket also filters applies the [API](api.md)'s filters if the API is enabled.
This includes a per-user config.

## Example
```toml
[sockets.notify]
path = "/ws"
filter.changes.deny = [{ attribute.id = "minecraft.players", attribute.exact = false }]
```

# Authentication
Similar to the [API](api.md) the WebSocket-Component allows for per-user configuration of filters. 
Also like the API these filters are additive (checks whether any filter allows the message).

The configuration for the WebSockets for each user is done via the `ws` (or `websocket`/`socket`) attributes.
The configuration has the following fields:

| field | type | description |
|-|-|-|
| filter | [Filter](filter.md) | Additional filters that can allow more messages to pass through. |