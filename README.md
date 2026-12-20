Status Server
-------------
[![Clippy Check](https://github.com/Schatten2021/status-server/actions/workflows/clippy-check.yml/badge.svg)](https://github.com/Schatten2021/status-server/actions/workflows/clippy-check.yml)
[![Tests](https://github.com/Schatten2021/status-server/actions/workflows/test-check.yml/badge.svg)](https://github.com/Schatten2021/status-server/actions/workflows/test-check.yml)

This is my own status-monitoring server.

For the development details & internal workings see [development](docs/development.md).

For upgrading from v3.* to v4.* see [docs/upgrades/v3_v4.md](docs/upgrades/v3_v4.md)

# Configuration

The program (`status-server run`) accepts a set of command-line arguments for very basic configuration (see `status-server --help` for reference).
These are:
- `-p`: Sets the port
- `-b`: binds to the given address
- `-c`: selects a different configuration file
- `-h`: prints the help
- `-V`: prints the version

Any further configuration is done inside the `config.toml` (or whichever toml file you passed to `-c`).

"Global" Configuration (i.e. ignored components) are in the `global` key for the config. 
(i.e. `global.ignored.components`)

On Unix platforms you can send `SIGUSR1` signal to the program to trigger a reload of the configuration file.

To check whether a configuration is valid, run `status-server check-config`.
This will list per-component whether the configuration is valid. 
For debug-builds it will also list the actual loaded configuration.

## Components
you can enable and disable Components (works at runtime) by putting their ids in the `ignored.components` 
global config field (so `global.ignored.components`).

**WARNING:** Ignoring a dependency of another Component will not allow that dependency to be added to the server, even if that breaks other Component. 
Deleting a Component by removing it and reloading the configuration also removes any dependants.
Ignored Components can ***NOT*** be added back by removing their `ignored.components` entry.

Each Component is configured via its `ID` and usually a suffix (so that e.g. future E-Mail status support can use `email.status`; NOTE: `notify` are also aliased as `notifications`). The ids for the "builtin" components are:

| Component  | ID          | suffix     | feature             | config reference                 |
|------------|-------------|------------|---------------------|----------------------------------|
| api        | `api`       | `frontend` | api                 | [ref](docs/config/api.md)        |
| websockets | `sockets`   | `notify`   | websockets          | [ref](docs/config/websockets.md) |
| frontend   | `frontend`  | none       | frontend            | no config                        |
| ntfy       | `ntfy`      | `notify`   | ntfy-notifications  | [ref](docs/config/ntfy.md)       |
| email      | `email`     | `notify`   | email-notifications | [ref](docs/config/email.md)      |
| minecraft  | `minecraft` | `status`   | minecraft-status    | [ref](docs/config/minecraft.md)  |
| website    | `website`   | `status`   | website-status      | [ref](docs/config/website.md)    |
| dataminer  | `miner`     | `status`   | dataminer-status    | [ref](docs/config/dataminer.md)  |
| names      | `names`     | none       | names               | [ref](docs/config/names.md)      |
| history    | `history`   | none       | history | [ref](docs/config/history.md)    |
| auth       | `auth`      | none       | auth    | [ref](docs/config/auth.md)       |

Additionally, many configurations use [filters](docs/config/filter.md) to provide a uniform filtering interface.

# Versioning 
This project uses [semantic versioning](https://semver.org/).
Each crate (and released binaries) are backwards compatible.

This is ensured via config-tests. 
Any change to any of the config tests is considered a breaking change.

What counts as a non-breaking change (for the binary):
- changes to the frontend UI
- changes to some internal behavior, that does not change exported types
  - includes changes to internal types, that aren't reflected in the API/config behavior!
    - These changes **would** be breaking for each crate. (yes the crates can have a different version than the released binary).

What counts as a breaking/feature change:
- changes to the API
  - Note: If the change is something like adding another (optional) field, this is not counted as breaking.
    - for responses this can be any field, for requests only optional fields.
- changes to some exported types in a crate
- changes to the configuration
 - Note: If the change is something like adding another optional field, this is not counted as breaking.