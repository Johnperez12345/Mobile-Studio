# Gemini MCP compatibility

Mobile Studio keeps the original MCP tool contracts internally. When a Gemini client connects, the MCP server adapts the advertised tool schemas and restores arguments before dispatching them to the original handlers.

## Automatic detection

The HTTP MCP server enables compatibility when the initializing client's clientInfo.name contains gemini.

You can also force it on an HTTP connection with either query string:

- `/mcp?schema=gemini`
- `/mcp?compat=gemini`

For the stdio bridge, set this environment variable before launching the bridge:

```sh
RUSTUDIO_MCP_SCHEMA=gemini
```

## Argument handling

- Nullable unions become a concrete schema plus `nullable: true`.
- Multi-branch unions are advertised as JSON-encoded string parameters when needed, avoiding Gemini function-declaration validators that reject `anyOf` mixed with sibling schema fields. The original union is used to parse and restore the returned JSON value before dispatch.
- Free-form object values (objects without declared properties) are advertised as JSON strings and parsed back into JSON objects before the original MCP tool handler runs.
- No-argument tools receive an internal optional placeholder for clients that reject empty parameter objects. The placeholder is removed before dispatch.
- Numeric enum values are represented as strings in the Gemini declaration and restored to their original JSON number when the mapping is unambiguous.
- Unsupported schema constraints are preserved as descriptive notes. `allOf` is merged only when its object properties and constraints can be combined without conflicts; conflicting intersections fail safely rather than being silently weakened.

## Verification status

The adapter includes unit tests for union and nullable schemas, nested free-form objects, arrays, numeric enums, empty-argument tools, and the MCP list/call round trip. The Gemini Quick-Setup panel provides a dedicated Streamable HTTP URL with `?schema=gemini` and a Gemini CLI `settings.json` example. A successful Rust build and Android CI run are still required before declaring the integration production-ready. A live Gemini CLI discovery and tool-call test is also required.
