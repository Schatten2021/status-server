History configuration
---------------------

| field | type | description |
|-|-|-|
| db | [database config](#db-config) | The configuration for the SQLite database |
| filter | [Filter](filter.md) | Filters incoming attribute changes.  |

NOTE: Filters only apply to **new** changes, not existing ones.
Other components (including [API](api.md)) **will** be able to use existing history entries.

# DB config
| field | type | default | description | 
|-|-|-|-|
| path | Path | `history.sqlite3` | path to the sqlite database. |
| element_lookup_table | String | `element` | The table in which to save the `element_id` => internal id lookup. |
| attribute_lookup_table | String | `attribute` | The table in which to save the `attribute_id` => internal id lookup. |
| attribute_change_table | String | `change` | The name of the table in which to save the attribute changes |

# Example
```toml
[history]
filter.elements.deny = ["foo"]
filter.attributes.deny = [{ id="website.last_seen" }, { id="minecraft.last_seen" }]

[history.db]
path = "db.sqlite3"
mode.standard = {
    element_lookup_table="element",
    attribute_lookup_table="attribute",
    online_state_change_table="online",
    attribute_change_table="attribute"
}
    
[history.fs_json]
base_path = "backup/history"
```
