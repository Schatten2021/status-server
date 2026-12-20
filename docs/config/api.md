API configuration
-----------------

| field             | type                                                                                     | description                                           |
|-------------------|------------------------------------------------------------------------------------------|-------------------------------------------------------|
| path              | String                                                                                   | The prefix of the API paths. |
| filter-attributes | [SingleFilter](filter.md#single-filter) of [AttributeChange](filter.md#attributematcher) | Filter the attributes to be displayed on the website  |
| filter-elements   | [SingleFilter](filter.md#single-filter) of Strings                                       | Filters the Elements based on their IDs               |

## Example
```toml
[api.frontend]
path = "/api" # the default path
attributes.allow = ["minecraft.players"] # do not display online player-count/players
```

# Auth
When used with the `auth` component, the API allows logging in via `/login` and authenticated requests.
Each user can have additional configs (though they are *additive* in what they allow!).
This can be done via the `api` attribute of the user which has these sub-attributes:

| field | type | description |
|-|-|-|
| filter-attributes | [SingleFilter](filter.md#single-filter) of [AttributeChange](filter.md#attributematcher) | See the global API config |
| filter-elements | [SingleFilter](filter.md#single-filter) of Strings   | See the global API config |
| admin | bool | ignores all other rules (+more in the future) |

Note: if any role a user has is an `admin` role, the user also is considered an admin.
Also, if any role the user has allows a certain attribute, the user will be able to see that attribute.