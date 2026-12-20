Auth configuration
------------------

The configuration for the Auth Component defines a list of users and roles.
Each user has a password that allows them to log in (e.g. via the API).
Users and Roles have different configurable attributes, though they are generally additive.

# Backends
## Config
| key | type | description |
|-|-|-|
| users | List of [User](#user) | Hardcoded list of users |
| roles | List of [Role](#role) | Hardcoded list of roles that exist. |
| session_duration | [Duration](https://kellnr.fms.nrw/docs/utils/0.5.2/doc/utils/duration_parsing/index.html) | The duration after which a session turns invalid. |

### User

| key | type | decription | 
|-|-|-|
| username | String | The username (ID) of the user |
| password | [Password](#password) | The password of the user |
| attributes | Map of string => Value | Custom attributes that are defined on a per-user basis |
| roles | List of role ids | The roles that the user posesses. |

#### Password
Either "hashed" (recommended; see `cargo run -- auth generate`) or "plaintext". 
Both are just a string.

Examples:
```toml
password.plaintext = "foo"
password2.hash = "$argon2id$v=19$m=19456,t=2,p=1$Qw1IBA6u0yk3auqi4FQKaw$NGF3rhTtcG3yKDFLA5glerSqyAl5D0Zm7Fm/rmESoG0" # also "foo"
```
### Role
| key | type | description |
|-|-|-|
| attributes | map String => value | Attributes for the given role. |
| name    | String      | The name of the role (as referenced by `user.roles`. |

# Example
```toml
[[roles]]
name = "buzz"
attributes.api.elements.default = "allow"
[[users]]
username = "foo"
# password: "bar"
password.plaintext = "$argon2id$v=19$m=19456,t=2,p=1$+q2JzFPvjYjQyozrh0wPkg$h1rN/Nt7ZqWvXd9EBcMSFkEUAwwD0Pk+/8r+t1qalzs"
roles = ["buzz"] # user is of role buzz => ignores api rules & can see everything.

# example admin user
[[users]]
username = "admin"
password.plaintext = "admin" # PLEASE DON'T DO THIS
attributes.api.admin = true
```