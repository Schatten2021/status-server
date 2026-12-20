# Development
These are the core concepts of the development:
- Everything should be as modular as possible.
  - Every component should be able to be enabled and disabled independently
- Things should still interoperate
- The server keeps track of multiple [elements](#elements).
- Standard things should be done via the [attributes](#attributes)
  - Different treatment of different attributes are just conventions
    - e.g. the `online` attribute.
  - Includes things like "when was this element last seen?"
- [components](#components) should have exactly 1 job.
  - components might (optionally) depend on other components
    - e.g. `api` optionally depending on `auth` or `history`
  - Component-specific things should be accessible via the component.
  - each component should be in its own crate
    - so changes in one component (i.e. frontend) don't force every other component to rebuild
    - grouped by category in `/components/`
- global conventions should be implemented in `status-server-utils`.

# Elements
Elements are the basic "unit" of status. 
They typically represent one entity whose status is being tracked, like a single webserver. 

Each element can have multiple [attributes](#attributes) that give more information on the state of the element.
These attributes can e.g. be how many people are online (for a minecraft server).

# Attributes
Each [element](#elements) can have any number of attributes.
These give additional information for the element and are (usually) displayed to the user.

Attributes have a hierarchical order, so `minecraft.players.online` is a sub-attribute of `minecraft.players`.
This is mainly interesting for configuration purposes as it allows filtering out entire groups of attributes (e.g. disallowing all `minecraft.players` attributes).

Each [component](#components) should keep track of each [element](#elements)'s state in its attributes.

# Components
A component represents an ability the server has.
They can be anything that add to the functionality of the server (e.g. an API, websockets, historization, a frontend, etc.).

Components provide the different [elements](#elements) that the server keeps track of.
They can be roughly categorized into 3 categories:
- Status 
  - provide additional elements 
  - keeps track of the state of elements (e.g. online vs. offline)
- Notifications
  - notify the user of changes in the states of elements
    - e.g. via E-Mail
  - Do _not_ create additional elements.
- other
  - Everything else.
  - Includes e.g. the API, the frontend, names, historization, authentication, etc.

A component can have additional "capabilities", like sending notifications or handling web-requests.
Additional capabilities are added in the `init` stage of the component creation.
