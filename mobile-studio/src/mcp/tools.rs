//! The tools the MCP server offers: name, group, whether a call changes
//! something, the description an agent reads and the input schema. Every
//! tool is always listed (a client may cache the list); a call to one whose
//! group is off in the panel fails with a message saying which switch.

use serde_json::{json, Value as J};

use super::settings::Group;

pub struct ToolDef {
    pub name: &'static str,
    pub group: Group,
    /// Changes the place, the session or the files (confirmation applies).
    pub write: bool,
    /// Writes the edit DataModel: refused during Play, and needs the live
    /// group when the open place is a Team Create session.
    pub doc_write: bool,
    pub description: &'static str,
    /// The `properties` of the input object schema, as JSON text.
    pub props: &'static str,
    pub required: &'static [&'static str],
}

const PATH: &str = r##"{"type": "string", "description": "An instance path as GetFullName gives it (\"Workspace.Map.Door\", \"game.ServerScriptService.Main\"; a name with dots or brackets is written [\"a.b\"]), or an id from get_tree (\"#1a2b…\")"}"##;

macro_rules! tool {
    ($name:literal, $group:ident, $write:literal, $doc:literal, $desc:literal, $props:expr, [$($req:literal),*]) => {
        ToolDef { name: $name, group: Group::$group, write: $write, doc_write: $doc, description: $desc, props: $props, required: &[$($req),*] }
    };
}

pub static TOOLS: &[ToolDef] = &[
    // ---- read
    tool!("session_info", Read, false, false,
        "MANDATORY CONNECTION CHECK: Call this tool first whenever the user asks whether Mobile Studio is connected, asks about the current Studio session/place, or asks what is open. Do not answer connection questions from memory or with a generic greeting. Returns the live Mobile Studio window status: pid, title, open place (file, Roblox place, live Team Create session), mode (edit / play / run), unsaved changes, instance count, enabled MCP tool groups, and other Mobile Studio windows with MCP on.",
        "{}", []),
    tool!("get_tree", Read, false, false,
        "Lists instances under a path, paged: path, class, id and child count each. Without filters it lists `depth` levels (default 1); with `class` / `name` it searches the whole subtree. Use `offset` with the returned `next_offset` for more.",
        r#"{"path": {"type": "string", "description": "Where to start (default \"game\"); a path or an id"},
            "depth": {"type": "integer", "minimum": 1, "maximum": 64},
            "class": {"type": "string", "description": "Only instances of this class or a subclass (IsA), e.g. \"LuaSourceContainer\", \"BasePart\""},
            "name": {"type": "string", "description": "Only names containing this (case-insensitive)"},
            "offset": {"type": "integer", "minimum": 0},
            "limit": {"type": "integer", "minimum": 1, "maximum": 2000, "description": "Default 200"}}"#, []),
    tool!("get_properties", Read, false, false,
        "An instance's class, path, properties (as project-file JSON: [x, y, z], enum names, …), attributes and tags. Lists the properties the instance has stored, or the ones named in `properties` (with defaults). Script Source is left out unless named (its length is given): use get_source.",
        r#"{"path": PATH, "properties": {"type": "array", "items": {"type": "string"}}}"#, ["path"]),
    tool!("get_source", Read, false, false,
        "A script's Source, optionally a line range (1-based, inclusive). Lines come back numbered.",
        r#"{"path": PATH, "start_line": {"type": "integer", "minimum": 1}, "end_line": {"type": "integer", "minimum": 1}}"#, ["path"]),
    tool!("grep_scripts", Read, false, false,
        "Searches every script's Source for a substring (case-sensitive); returns path:line: text for each match.",
        r#"{"pattern": {"type": "string"}, "limit": {"type": "integer", "minimum": 1, "maximum": 2000, "description": "Default 200 matches"}}"#, ["pattern"]),
    tool!("read_output", Read, false, false,
        "The Output panel's lines since a cursor (each line has a `seq`; pass the returned `next` back as `since` to tail). Filter by level and text. The first call without `since` returns the last `limit` lines.",
        r#"{"since": {"type": "integer", "minimum": 0}, "levels": {"type": "array", "items": {"enum": ["print", "info", "warn", "error"]}}, "contains": {"type": "string"}, "limit": {"type": "integer", "minimum": 1, "maximum": 5000, "description": "Default 200"}}"#, []),
    tool!("clear_output", Edit, false, false,
        "Clears all lines in the Output panel.",
        "{}", []),
    tool!("get_selection", Read, false, false,
        "Returns the paths of all currently selected instances in the Explorer / 3D viewport.",
        "{}", []),
    tool!("set_selection", Edit, false, false,
        "Replaces the current Studio selection with the given instance paths (pass an empty array to clear selection).",
        r#"{"paths": {"type": "array", "items": PATH}}"#, ["paths"]),
    tool!("get_camera", Read, false, false,
        "Returns the current editor camera position [x, y, z], yaw/pitch in degrees, and vertical fov.",
        "{}", []),
    tool!("screenshot", Read, false, false,
        "A PNG of the 3D view once everything in sight has loaded (or after 20 s). Returned as an image; with `path` it is also saved there.",
        r#"{"path": {"type": "string", "description": "Also save the PNG here (absolute path)"}}"#, []),
    tool!("list_plugins", Read, false, false,
        "The Studio plugins loaded in this window: id, name, file, whether running, errors.",
        "{}", []),
    tool!("file_sync_status", Read, false, false,
        "File Sync (the File Sync button): the Rojo / Argon project attached to this window's place, if any — project file, place, mapped paths and whether the place has them, changes waiting for an OK (with the reason: threshold, live guard, attach preview), live script commits being followed (sent / conflict), the last sync, the error, the settings that matter, and the last `log_lines` log entries (each change with its file and, in live places, sent / confirmed / failed).",
        r#"{"log_lines": {"type": "integer", "minimum": 0, "maximum": 500, "description": "Default 30"}}"#, []),
    tool!("file_sync_diff", Read, false, false,
        "Compares every file of the attached project with the open place and lists what \"files win\" would change now (create / set / delete, with the file each comes from); changes nothing. Use it to see whether the window has what's on disk. source_diffs adds line diffs of script sources.",
        r#"{"source_diffs": {"type": "boolean", "description": "Default false"}, "diff_lines": {"type": "integer", "minimum": 1, "maximum": 5000, "description": "Lines per script diff, default 200"}}"#, []),
    tool!("team_create_status", Read, false, false,
        "The live Team Create session of this window, if any: joining / connected, place and universe, instance count, edits that could not be sent (unsynced) and why, the edits sent in the last 10 s (a disconnect may still drop those), script drafts (path, submitted, conflicting) and script commits waiting for the server. The server doesn't acknowledge plain edits: a rejected one ends the connection, and edits that can't be sent are warned about in the Output (team_create_wait collects them).",
        "{}", []),
    // ---- edit
    tool!("run_luau", Edit, true, false,
        "Runs Luau like the Command Bar and returns the chunk's return values (as JSON; Instances as full names) and the Output printed while it ran. target \"edit\" (default) runs in the edit DataModel (needs no Play; on a live Team Create place its writes reach the server and need the live group); \"server\" / \"client\" run in the Play DataModels (Play group). The chunk may yield (task.wait); it is waited for up to `timeout` seconds.",
        r#"{"code": {"type": "string"}, "target": {"enum": ["edit", "server", "client"]}, "timeout": {"type": "number", "minimum": 0.1, "maximum": 600, "description": "Seconds, default 15"}}"#, ["code"]),
    tool!("set_properties", Edit, true, true,
        "Sets properties, attributes and tags of one instance as one undo step. Values are project-file JSON (Rojo): true, 4, \"Neon\", [1, 2, 3], [r, g, b] (0-1, or 0-255 when a part's Color has a component above 1), {\"Vector3\": [1,2,3]} for an explicit type. Name renames. Attributes: {name: value or null to remove}. Everything is checked before anything changes.",
        r#"{"path": PATH, "properties": {"type": "object"}, "attributes": {"type": "object"}, "tags": {"type": "array", "items": {"type": "string"}, "description": "Replaces the instance's tags"}}"#, ["path"]),
    tool!("set_source", Edit, true, true,
        "Replaces a script's Source (one undo step). On a live Team Create place this makes a private draft; commit it with team_create_commit_drafts.",
        r#"{"path": PATH, "source": {"type": "string"}}"#, ["path", "source"]),
    tool!("create_instance", Edit, true, true,
        "Creates an instance under `parent` with optional name and properties (project-file JSON values). Returns its path and id.",
        r#"{"parent": PATH, "class": {"type": "string"}, "name": {"type": "string"}, "properties": {"type": "object"}}"#, ["parent", "class"]),
    tool!("clone_instance", Edit, true, true,
        "Copies an instance (with its descendants) under `parent` (default: its own parent). Returns the copy's path and id.",
        r#"{"path": PATH, "parent": PATH}"#, ["path"]),
    tool!("delete_instances", Edit, true, true,
        "Deletes instances (and their descendants) in one undo step. Services and the DataModel can't be deleted.",
        r#"{"paths": {"type": "array", "items": PATH}}"#, ["paths"]),
    tool!("move_instance", Edit, true, true,
        "Moves an instance under a new parent and/or renames it.",
        r#"{"path": PATH, "parent": PATH, "name": {"type": "string"}}"#, ["path"]),
    tool!("insert_model", Edit, true, true,
        "Inserts the instances of a .rbxm / .rbxmx file under `parent` (default Workspace).",
        r#"{"file": {"type": "string", "description": "Absolute path"}, "parent": PATH}"#, ["file"]),
    tool!("apply_project", Edit, true, true,
        "Pushes a Rojo / Argon project into the open place: reads the project file (or the folder's default.project.json), compares every instance it maps with the place, and creates what's missing, sets what differs (script Source included) and, with delete_extra, deletes what the project's folders no longer have. dry_run (the default) only reports the plan. Applied as one undo step; on a live Team Create place script changes become drafts to commit.",
        r#"{"project": {"type": "string", "description": "A *.project.json or a folder with one"}, "dry_run": {"type": "boolean", "description": "Default true"}, "delete_extra": {"type": "boolean", "description": "Delete place instances under mapped folders that the project doesn't have (default false)"}}"#, ["project"]),
    tool!("file_sync_attach", Edit, true, true,
        "Attaches a Rojo / Argon project to the open place (any place: a file, a Roblox place, a live Team Create session) as the File Sync button does: files saved on disk from then on reach the place (and the Team Create server). on_attach: \"preview\" (default: the differences wait, see file_sync_status; file_sync_apply makes the files win), \"files\" (applied at once, still waiting over the threshold / in live places), \"place\" (the place is kept; only later file changes sync). remember (default true) attaches it again when this place opens.",
        r#"{"project": {"type": "string", "description": "A *.project.json or a folder with one (absolute)"}, "on_attach": {"enum": ["preview", "files", "place"]}, "remember": {"type": "boolean"}}"#, ["project"]),
    tool!("file_sync_apply", Edit, true, true,
        "Applies the File Sync changes waiting for an OK (planned again against the files and the place as they are now), or with all=true makes the whole place match every file now; skip=true drops the waiting changes instead. Returns the log of what changed. In a live place, script sources are committed and followed (file_sync_status).",
        r#"{"all": {"type": "boolean"}, "skip": {"type": "boolean"}}"#, []),
    tool!("file_sync_detach", Edit, true, false,
        "Detaches the File Sync project (files stop syncing). forget=true also stops it attaching again when this place opens.",
        r#"{"forget": {"type": "boolean"}}"#, []),
    tool!("undo", Edit, true, true, "Undoes the last change (as Ctrl+Z).", "{}", []),
    tool!("redo", Edit, true, true, "Redoes the last undone change (as Ctrl+Y).", "{}", []),
    tool!("load_plugin", Edit, true, false,
        "Loads a Studio plugin file (.rbxm / .rbxmx / .lua / .luau) into the open window, as if it were in the Plugins folder (it runs at once).",
        r#"{"file": {"type": "string", "description": "Absolute path"}}"#, ["file"]),
    tool!("reload_plugin", Edit, true, false,
        "Reads a loaded plugin's file again and restarts it (by id or name from list_plugins).",
        r#"{"plugin": {"type": ["string", "integer"]}}"#, ["plugin"]),
    tool!("unload_plugin", Edit, true, false,
        "Stops and removes a loaded plugin (by id or name).",
        r#"{"plugin": {"type": ["string", "integer"]}}"#, ["plugin"]),
    tool!("ui_action", Edit, true, false,
        "Runs an editor menu / ribbon action by id, as clicking it: e.g. \"save\", \"test\", \"stop\", \"group\", \"panel_output\", or a plugin's \"plugin-button:TOOLBAR/BUTTON\" / \"plugin-action:ID\".",
        r#"{"action": {"type": "string"}}"#, ["action"]),
    // ---- play
    tool!("play", Play, true, false,
        "Starts a test session and waits until it runs: mode \"play\" (Play: server + your client, the default) or \"run\" (server only). Returns the session's state.",
        r#"{"mode": {"enum": ["play", "run"]}}"#, []),
    tool!("stop", Play, true, false, "Stops Play / Run and waits until the editor is back in edit mode.", "{}", []),
    tool!("send_input", Play, true, false,
        "Sends keyboard and mouse input to the window as a person would (in Play the game gets it). Each step: {\"key\": \"W\", \"hold\": 0.5} (egui key names: A-Z, Num0-9, Space, Enter, Escape, Tab, ArrowUp…, F1…), {\"click\": [x, y]} (3D view pixels), {\"type\": \"text\"}, {\"wheel\": notches}, {\"move\": [dx, dy]} (raw mouse motion), with optional \"at\" seconds from now. Waits until the last step has happened.",
        r#"{"steps": {"type": "array", "items": {"type": "object"}}}"#, ["steps"]),
    tool!("set_camera", Play, true, false,
        "Moves the editor camera (edit mode or the server view): position [x, y, z], yaw and pitch in degrees, optional vertical fov.",
        r#"{"position": {"type": "array", "items": {"type": "number"}}, "yaw": {"type": "number"}, "pitch": {"type": "number"}, "fov": {"type": "number"}}"#, ["position"]),
    // ---- places
    tool!("open_place", Places, true, false,
        "Opens a place or model file (.rbxl / .rbxlx / .rbxm / .rbxmx) or a project folder / *.project.json, replacing the open place. Refuses when the open place has unsaved changes unless discard_changes is true.",
        r#"{"file": {"type": "string"}, "discard_changes": {"type": "boolean"}}"#, ["file"]),
    tool!("open_roblox_place", Places, true, false,
        "Opens a place from Roblox (as File > Open from Roblox), optionally a version or as a local copy, and waits until it has loaded.",
        r#"{"place_id": {"type": "integer"}, "version": {"type": "integer"}, "local_copy": {"type": "boolean"}, "discard_changes": {"type": "boolean"}}"#, ["place_id"]),
    tool!("join_team_create", Places, true, false,
        "Joins a Team Create session (universe and place ids) and waits until its DataModel is in (up to 3 minutes).",
        r#"{"universe_id": {"type": "integer"}, "place_id": {"type": "integer"}, "discard_changes": {"type": "boolean"}}"#, ["universe_id", "place_id"]),
    tool!("save_place", Places, true, false,
        "Writes the open place to a file (.rbxl binary or .rbxlx XML by extension). By default a copy: the window keeps its place (a live Team Create session stays live). copy=false makes the file the place's own (as File > Save As), not allowed for live places.",
        r#"{"file": {"type": "string", "description": "Absolute path"}, "copy": {"type": "boolean", "description": "Default true"}}"#, ["file"]),
    // ---- live
    tool!("team_create_commit_drafts", Live, true, false,
        "Commits live script drafts to the Team Create server (all of them, or the given scripts), as the script tab's Commit button. Reports what was sent; the server confirms commits asynchronously (see team_create_status).",
        r#"{"paths": {"type": "array", "items": PATH}}"#, []),
    tool!("team_create_discard_drafts", Live, true, false,
        "Throws away live script drafts (all, or the given scripts) and puts the server's Source back.",
        r#"{"paths": {"type": "array", "items": PATH}}"#, []),
    tool!("team_create_wait", Live, false, false,
        "Waits until the live session has had no edit sent for `quiet` seconds (default 3) and no pending script commits, or `timeout` (default 30). Reports whether the connection is still up, edits that failed or were not sent since `since` (a seq from team_create_status), and the drafts left. Use after a batch of writes before verifying.",
        r#"{"quiet": {"type": "number", "minimum": 0, "maximum": 60}, "timeout": {"type": "number", "minimum": 1, "maximum": 600}}"#, []),
];

pub fn all_tools() -> impl Iterator<Item = &'static ToolDef> {
    TOOLS
        .iter()
        .chain(super::tools_extra::EXTRA_TOOLS.iter())
        .chain(super::eclipse::TOOLS.iter())
}

pub fn find(name: &str) -> Option<&'static ToolDef> {
    all_tools().find(|t| t.name == name)
}

// Gemini's connected-app tool budget is limited. Keep the stable, high-use
// editor controls directly available, and expose the rest of the 500+ catalog
// through search + execute so animation, plugins, asset, and specialist tools
// remain reachable without sending hundreds of declarations on every turn.
const GEMINI_DIRECT_EXTRA: &[&str] = &[
    "anim_list_rigs",
    "anim_inspect_rig",
    "anim_create",
    "anim_playback",
    "anim_list_joints",
    "anim_list_clips",
    "anim_set_pose",
    "anim_set_frame_poses",
];

const GEMINI_SEARCH_TOOL: &str = "mobile_studio_search_tools";
const GEMINI_CALL_TOOL: &str = "mobile_studio_call_tool";

fn is_gemini_direct_tool(name: &str) -> bool {
    TOOLS.iter().any(|tool| tool.name == name)
        || GEMINI_DIRECT_EXTRA.contains(&name)
}

pub fn is_gemini_tool(name: &str) -> bool {
    is_gemini_direct_tool(name) || name == GEMINI_SEARCH_TOOL || name == GEMINI_CALL_TOOL
}

/// Gemini receives a compact set of 54 declarations. The search tool exposes
/// the full catalog on demand; the call tool dispatches a discovered tool
/// through the same Mobile Studio permission and confirmation path.
pub fn list_gemini() -> Result<Vec<J>, String> {
    let direct = TOOLS.iter().chain(
        all_tools().filter(|tool| GEMINI_DIRECT_EXTRA.contains(&tool.name))
    );
    let mut listed = list_from(direct);
    for tool in &mut listed {
        let original = tool.get("inputSchema").cloned().unwrap_or_else(|| json!({"type":"object","properties":{}}));
        let mut clean = super::gemini_schema::sanitize_schema(&original)?;
        let props = clean.get_mut("properties").and_then(J::as_object_mut);
        if let Some(props) = props {
            if props.is_empty() {
                props.insert("__mobile_studio_no_args".into(), json!({
                    "type":"string",
                    "description":"Internal compatibility placeholder. Do not provide a value."
                }));
                let desc = tool.get("description").and_then(J::as_str).unwrap_or("").to_owned();
                tool["description"] = json!(format!("{desc} This tool takes no arguments; ignore the internal placeholder property."));
            }
        }
        tool["inputSchema"] = clean;
    }
    listed.push(json!({
        "name": GEMINI_SEARCH_TOOL,
        "description": "Search the complete Mobile Studio MCP catalog (including all animation, plugin, UI, asset, scripting, testing, and collaboration actions). Call this before any task that needs a tool not listed directly. Then use mobile_studio_call_tool with the exact tool name and JSON arguments returned here.",
        "inputSchema": {
            "type": "object",
            "properties": {
                "query": {"type":"string","description":"What you want to do, e.g. create an animation, edit a plugin, insert an asset, or configure UI."},
                "limit": {"type":"integer","minimum":1,"maximum":10,"description":"Maximum matching tools to return; defaults to 8."}
            },
            "required": ["query"]
        },
        "annotations": {"readOnlyHint":true,"destructiveHint":false,"openWorldHint":false}
    }));
    listed.push(json!({
        "name": GEMINI_CALL_TOOL,
        "description": "Execute one Mobile Studio MCP tool discovered with mobile_studio_search_tools. Put its exact name in tool_name and its arguments as a JSON-encoded object string in arguments_json. Mobile Studio still applies the original tool-group permissions and write confirmations.",
        "inputSchema": {
            "type": "object",
            "properties": {
                "tool_name": {"type":"string","description":"Exact tool name returned by mobile_studio_search_tools."},
                "arguments_json": {"type":"string","description":"JSON object string matching that tool's input schema. Use \"{}\" for no arguments."}
            },
            "required": ["tool_name","arguments_json"]
        },
        "annotations": {"readOnlyHint":false,"destructiveHint":true,"openWorldHint":true}
    }));
    Ok(listed)
}

/// Find tools across the entire Mobile Studio catalog and return their original
/// names, descriptions, and original MCP input schemas for the model to read.
pub fn search_gemini_tools(query: &str, limit: usize) -> Result<Vec<J>, String> {
    let terms: Vec<String> = query.to_ascii_lowercase()
        .split(|ch: char| !ch.is_ascii_alphanumeric())
        .filter(|term| term.len() > 1)
        .map(str::to_owned)
        .collect();
    if terms.is_empty() {
        return Ok(Vec::new());
    }
    let mut ranked: Vec<(i32, &'static ToolDef)> = all_tools()
        .filter(|tool| !is_gemini_direct_tool(tool.name))
        .filter_map(|tool| {
            let name = tool.name.to_ascii_lowercase();
            let description = tool.description.to_ascii_lowercase();
            let mut score = 0;
            for term in &terms {
                if name.split('_').any(|part| part == term) { score += 12; }
                else if name.contains(term) { score += 7; }
                if description.contains(term) { score += 2; }
            }
            (score > 0).then_some((score, tool))
        })
        .collect();
    ranked.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| a.1.name.cmp(b.1.name)));
    let mut results = Vec::new();
    for (_, tool) in ranked.into_iter().take(limit.clamp(1, 10)) {
        let props: J = serde_json::from_str(&tool.props.replace("PATH", PATH))
            .map_err(|e| format!("invalid schema for {}: {e}", tool.name))?;
        let mut schema = json!({"type":"object","properties":props});
        if !tool.required.is_empty() { schema["required"] = json!(tool.required); }
        results.push(json!({
            "name": tool.name,
            "description": format!("[{}] {}", tool.group.key(), tool.description),
            "inputSchema": schema
        }));
    }
    Ok(results)
}

/// Restores the exact JSON value shape expected by the original MCP tool.
pub fn restore_gemini_args(name: &str, args: J) -> Result<J, String> {
    let Some(def) = find(name) else { return Ok(args) };
    let props: J = serde_json::from_str(&def.props.replace("PATH", PATH))
        .map_err(|e| format!("could not rebuild original schema for {name}: {e}"))?;
    let mut original = json!({"type":"object","properties":props});
    if !def.required.is_empty() {
        original["required"] = json!(def.required);
    }
    let mut restored = super::gemini_schema::restore_value(&args, &original)?;
    super::gemini_schema::strip_no_args_placeholder(&mut restored);
    Ok(restored)
}

/// The `tools/list` entries.
pub fn list() -> Vec<J> {
    list_from(all_tools())
}

fn list_from<'a>(tools: impl Iterator<Item = &'a ToolDef>) -> Vec<J> {
    tools.map(|t| {
            let props: J = serde_json::from_str(&t.props.replace("PATH", PATH)).expect("tool schema JSON");
            let mut schema = json!({ "type": "object", "properties": props });
            if !t.required.is_empty() {
                schema["required"] = json!(t.required);
            }
            json!({
                "name": t.name,
                "description": format!("[{}] {}", t.group.key(), t.description),
                "inputSchema": schema,
                "annotations": {
                    "readOnlyHint": !t.write,
                    "destructiveHint": t.write,
                    "openWorldHint": matches!(t.group, Group::Live | Group::Places),
                },
            })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gemini_gets_compact_tools_and_can_discover_the_full_catalog() {
        let list = list_gemini().expect("Gemini schemas should sanitize");
        assert_eq!(list.len(), 54, "Gemini should expose 54 compact declarations, got {}", list.len());
        assert!(list.len() < 512, "Gemini declaration count must stay under its API limit");
        assert!(list.iter().any(|tool| tool["name"] == "session_info"));
        assert!(list.iter().any(|tool| tool["name"] == "get_tree"));
        assert!(list.iter().any(|tool| tool["name"] == "anim_create"));
        assert!(list.iter().any(|tool| tool["name"] == "mobile_studio_search_tools"));
        assert!(list.iter().any(|tool| tool["name"] == "mobile_studio_call_tool"));
        assert!(is_gemini_tool("session_info"));
        assert!(is_gemini_tool("anim_create"));
        assert!(is_gemini_tool("mobile_studio_search_tools"));
        assert!(!is_gemini_tool("anim_publish_to_roblox"));
    }

    #[test]
    fn gemini_search_finds_specialist_tools_without_exposing_all_declarations() {
        let results = search_gemini_tools("publish animation to roblox", 8).unwrap();
        assert!(results.iter().any(|tool| tool["name"] == "anim_publish_to_roblox"));
        assert!(results.len() <= 8);
    }

    #[test]
    fn every_schema_parses_and_names_are_unique() {
        let list = list();
        let total = all_tools().count();
        assert_eq!(list.len(), total);
        assert!(total >= 500, "expected 500+ MCP tools, got {total}");
        let mut names: Vec<&str> = all_tools().map(|t| t.name).collect();
        names.sort();
        names.dedup();
        assert_eq!(names.len(), total);
        for t in &list {
            let props = t["inputSchema"]["properties"].as_object().unwrap();
            for r in t["inputSchema"]["required"].as_array().into_iter().flatten() {
                assert!(props.contains_key(r.as_str().unwrap()), "{}: required {r} isn't a property", t["name"]);
            }
        }
        // Read tools never write; live tools are the live group's.
        assert!(all_tools().filter(|t| t.group == Group::Read).all(|t| !t.write && !t.doc_write));
        assert!(find("team_create_commit_drafts").is_some_and(|t| t.group == Group::Live));
    }
}
