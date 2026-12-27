"""The add-on's panels, buttons, menus and 3D-view hints. What they do is in core.py."""
import math
import os

import bpy

from . import core

props = core.props


def escape(name):
    return '["%s"]' % bpy.utils.escape_identifier(name)


def targets(context):
    """The objects a button acts on: every selected one, and the active one."""
    chosen = list(context.selected_objects)
    if context.object and context.object not in chosen:
        chosen.append(context.object)
    return chosen


def redraw():
    for window in bpy.context.window_manager.windows:
        for area in window.screen.areas:
            if area.type in ("VIEW_3D", "PROPERTIES"):
                area.tag_redraw()


def entry_named(context, name):
    thing = context.object
    return core.entry_for(thing, name) if thing else core.table().entry(name)


def about_of(context, name):
    entry = entry_named(context, name) if name else None
    return (entry or {}).get("about", "") or name


# -- Buttons ---------------------------------------------------------------------------
class Reload(bpy.types.Operator):
    bl_idname = "bevy_ps2.reload"
    bl_label = "Reload"
    bl_description = "Read the game's list of properties and kinds again. It is also read by itself whenever the file changes"

    def execute(self, context):
        core.reload(context.scene)
        start_watching()
        redraw()
        self.report({"INFO"}, core.State.error or f"read {len(core.table().kinds)} kinds, {len(core.table().properties)} properties")
        return {"FINISHED"}


class SetField(bpy.types.Operator):
    bl_idname = "bevy_ps2.set_field"
    bl_label = "Set"
    bl_options = {"UNDO"}
    name: bpy.props.StringProperty()

    @classmethod
    def description(cls, context, properties):
        return f"{about_of(context, properties.name)}. Give the selected objects a value of their own, starting from the default"

    def execute(self, context):
        for thing in targets(context):
            entry = core.entry_for(thing, self.name)
            if entry and self.name not in thing.keys():
                core.write(thing, entry)
        return {"FINISHED"}


class ResetField(bpy.types.Operator):
    bl_idname = "bevy_ps2.reset_field"
    bl_label = "Reset to default"
    bl_description = "Remove the value from the selected objects: the default applies again, and follows the code when the code changes"
    bl_options = {"UNDO"}
    name: bpy.props.StringProperty()

    def execute(self, context):
        for thing in targets(context):
            core.remove(thing, self.name)
        return {"FINISHED"}


class CopyField(bpy.types.Operator):
    bl_idname = "bevy_ps2.copy_field"
    bl_label = "Copy to selected"
    bl_description = "Give every selected object the active object's value"
    bl_options = {"UNDO"}
    name: bpy.props.StringProperty()

    def execute(self, context):
        source = context.object
        if source is None or self.name not in source.keys():
            return {"CANCELLED"}
        value = source[self.name]
        value = value.to_list() if hasattr(value, "to_list") else value
        for thing in targets(context):
            entry = core.entry_for(thing, self.name)
            if thing != source and entry:
                core.write(thing, entry, value)
        return {"FINISHED"}


_offered = []  # (Blender keeps no reference to a list a callback returns.)


class Pick(bpy.types.Operator):
    bl_idname = "bevy_ps2.pick"
    bl_label = "Choose"
    bl_options = {"UNDO"}
    bl_property = "choice"
    name: bpy.props.StringProperty()
    value: bpy.props.StringProperty(options={"SKIP_SAVE"})
    clear: bpy.props.BoolProperty(options={"SKIP_SAVE"})

    def offered(self, context):
        global _offered
        entry = entry_named(context, self.name)
        _offered = [(one, one, "") for one in (core.candidates(entry, context.object, context.scene) if entry else [])] or [("", "(nothing fits)", "")]
        return _offered

    choice: bpy.props.EnumProperty(items=offered, options={"SKIP_SAVE"})

    @classmethod
    def description(cls, context, properties):
        return f"{about_of(context, properties.name)}. Choose from what fits"

    def invoke(self, context, event):
        if self.value or self.clear:
            return self.execute(context)
        context.window_manager.invoke_search_popup(self)
        return {"FINISHED"}

    def execute(self, context):
        chosen = self.value or (self.choice if not self.clear else "")
        for thing in targets(context):
            entry = core.entry_for(thing, self.name)
            if entry is None:
                continue
            kind = entry.get("type")
            if entry.get("list"):
                # One more on the list, or with `clear` the last one off it.
                parts = props.list_of(props.plain(core.python_value(thing[self.name]))) if self.name in thing.keys() else []
                parts = parts[:-1] if self.clear else parts + ([chosen] if chosen else [])
                if parts:
                    core.write(thing, entry, ", ".join(parts))
                else:
                    core.remove(thing, self.name)
            elif not chosen:
                core.remove(thing, self.name)
            elif kind in ("object", "mesh") and bpy.data.objects.get(chosen):
                # A pointer: it follows the object when it is renamed.
                core.write(thing, entry, bpy.data.objects[chosen])
            else:
                core.write(thing, entry, chosen)
        core.stamp_instances(context.scene)
        return {"FINISHED"}


class ToggleFlag(bpy.types.Operator):
    bl_idname = "bevy_ps2.toggle_flag"
    bl_label = "Toggle"
    bl_options = {"UNDO"}
    name: bpy.props.StringProperty()
    bit: bpy.props.IntProperty()

    @classmethod
    def description(cls, context, properties):
        return f"{about_of(context, properties.name)}. Switch this one on or off for the selected objects"

    def execute(self, context):
        active = context.object
        entry = core.entry_for(active, self.name) if active else None
        if entry is None:
            return {"CANCELLED"}
        now = int(active.get(self.name, core.default_value(entry))) ^ (1 << self.bit)
        for thing in targets(context):
            if core.entry_for(thing, self.name):
                core.write(thing, entry, now)
        return {"FINISHED"}


class AddProperty(bpy.types.Operator):
    bl_idname = "bevy_ps2.add_property"
    bl_label = "Add"
    bl_options = {"UNDO"}
    name: bpy.props.StringProperty()

    @classmethod
    def description(cls, context, properties):
        entry = core.table().entry(properties.name) or {}
        where = f" Goes on {entry['on']}." if entry.get("on") else ""
        return f"{entry.get('about', properties.name)}{where}"

    def execute(self, context):
        entry = core.table().entry(self.name)
        if entry is None:
            return {"CANCELLED"}
        for thing in targets(context):
            if self.name not in thing.keys():
                core.write(thing, entry)
        return {"FINISHED"}


class RemoveProperty(bpy.types.Operator):
    bl_idname = "bevy_ps2.remove_property"
    bl_label = "Remove"
    bl_description = "Take the property, and the ones that belong beside it, off the selected objects"
    bl_options = {"UNDO"}
    name: bpy.props.StringProperty()

    def execute(self, context):
        beside = [e["name"] for e in core.table().properties.values() if self.name in core.beside(e)]
        for thing in targets(context):
            core.remove(thing, self.name)
            # (A companion of two properties stays while the other is there.)
            for name in beside:
                core.remove(thing, name)
        return {"FINISHED"}


class RenameProperty(bpy.types.Operator):
    bl_idname = "bevy_ps2.rename_property"
    bl_label = "Rename"
    bl_description = "Give the property the name the game knows, keeping its value, on the selected objects"
    bl_options = {"UNDO"}
    old: bpy.props.StringProperty()
    new: bpy.props.StringProperty()

    def execute(self, context):
        for thing in targets(context):
            if self.old in thing.keys() and self.new not in thing.keys():
                value = thing[self.old]
                value = value.to_list() if hasattr(value, "to_list") else value
                del thing[self.old]
                entry = core.entry_for(thing, self.new)
                if entry:
                    core.write(thing, entry, value)
                else:
                    thing[self.new] = value
        return {"FINISHED"}


class Finding(bpy.types.PropertyGroup):
    level: bpy.props.StringProperty()
    thing: bpy.props.StringProperty()
    message: bpy.props.StringProperty()
    fix: bpy.props.StringProperty()


class CheckScene(bpy.types.Operator):
    bl_idname = "bevy_ps2.check_scene"
    bl_label = "Check scene"
    bl_description = "List everything in this file the game would not understand: names, properties, references, levels of detail"

    def execute(self, context):
        manager = context.window_manager
        manager.bevy_ps2_findings.clear()
        found = core.check_scene(context.scene)
        for one in found:
            item = manager.bevy_ps2_findings.add()
            item.level, item.thing, item.message, item.fix = one.level, one.thing, one.message, one.fix
        manager.bevy_ps2_checked = f"{len(found)} to look at" if found else "nothing wrong"
        self.report({"WARNING" if found else "INFO"}, manager.bevy_ps2_checked)
        return {"FINISHED"}


class SelectFinding(bpy.types.Operator):
    bl_idname = "bevy_ps2.select_finding"
    bl_label = "Select"
    bl_description = "Select the object this is about"
    thing: bpy.props.StringProperty()

    def execute(self, context):
        thing = context.scene.objects.get(self.thing)
        if thing is None:
            return {"CANCELLED"}
        for other in context.selected_objects:
            other.select_set(False)
        try:
            thing.select_set(True)
            context.view_layer.objects.active = thing
        except RuntimeError:
            return {"CANCELLED"}  # hidden, or in another view layer
        return {"FINISHED"}


class FixRenamed(bpy.types.Operator):
    bl_idname = "bevy_ps2.fix_renamed"
    bl_label = "Fix renamed"
    bl_description = "Give every property that was renamed in the game its new name, in the whole file, keeping the values"
    bl_options = {"UNDO"}

    def execute(self, context):
        count = core.fix_renamed(context.scene)
        self.report({"INFO"}, f"renamed {count}")
        return bpy.ops.bevy_ps2.check_scene()


class MarkCopies(bpy.types.Operator):
    bl_idname = "bevy_ps2.mark_copies"
    bl_label = "Mark copies"
    bl_description = "Write on every collection instance which collection it is a copy of (InstanceOf, and PropSpawn for a prop): the export does not say. Saving and exporting do this too"
    bl_options = {"UNDO"}

    def execute(self, context):
        self.report({"INFO"}, f"marked {core.stamp_instances(context.scene)}")
        return {"FINISHED"}


class Export(bpy.types.Operator):
    bl_idname = "bevy_ps2.export"
    bl_label = "Export for bevy-ps2"
    bl_description = "Export every LVL_, COL_, PROP_ and CH_ collection into the game's assets folder, with the settings the converter expects"

    def execute(self, context):
        try:
            written = core.export_all(context.scene)
        except RuntimeError as error:
            self.report({"ERROR"}, str(error))
            return {"CANCELLED"}
        self.report({"INFO"}, f"exported {len(written)} collections")
        return {"FINISHED"}


class SetRole(bpy.types.Operator):
    bl_idname = "bevy_ps2.set_role"
    bl_label = "Make it"
    bl_options = {"UNDO"}
    prefix: bpy.props.StringProperty()

    @classmethod
    def description(cls, context, properties):
        role = core.ROLES.get(properties.prefix, (None,))[0]
        return f"Rename the active collection so that it is {core.ROLE_TEXT[role]}"

    def execute(self, context):
        if context.collection is None or context.collection == context.scene.collection:
            self.report({"ERROR"}, "choose a collection in the Outliner first")
            return {"CANCELLED"}
        core.set_role(context.collection, self.prefix)
        return {"FINISHED"}


class AddCoarser(bpy.types.Operator):
    bl_idname = "bevy_ps2.add_coarser"
    bl_label = "Add a coarser version"
    bl_description = "Copy the object beside itself as <name>_LOD1 (or the next free number), with a LodDistance: simplify the copy, and the game shows it from further away"
    bl_options = {"UNDO"}

    def execute(self, context):
        if context.object is None:
            return {"CANCELLED"}
        core.add_coarser(context.object)
        return {"FINISHED"}


class PreviewLevels(bpy.types.Operator):
    bl_idname = "bevy_ps2.preview_levels"
    bl_label = "Preview levels"
    bl_description = "Work out what the converter would make of this object: the triangles, texture size, colours and distance of each version"

    def execute(self, context):
        thing = context.object
        if thing is None or thing.type != "MESH":
            return {"CANCELLED"}
        lines = [f"{thing.name}: {core.triangles_of(thing):,} triangles as it is"]
        for label, triangles, side, colours, distance in core.lod_preview(thing):
            texture = f"{side} px, {colours} colours" if side else "no texture"
            lines.append(f"{label}: {triangles:,} triangles, {texture}" + (f", from {distance:g} m" if distance else ""))
        context.window_manager.bevy_ps2_preview = "\n".join(lines)
        return {"FINISHED"}


class LodRows(bpy.types.Operator):
    bl_idname = "bevy_ps2.lod_rows"
    bl_label = "Levels"
    bl_options = {"UNDO"}
    change: bpy.props.IntProperty()

    @classmethod
    def description(cls, context, properties):
        if properties.change:
            return "One coarser version more or fewer for the selected objects"
        return "Write every level's numbers onto the object, so that each can be changed here. Until then they follow the game's settings"

    def execute(self, context):
        known = core.table()
        for thing in targets(context):
            if thing.type != "MESH":
                continue
            settings = core.lod_settings(thing)
            levels = max(0, min(3, int(settings["LodLevels"]) + self.change))
            core.write(thing, known.entry("LodLevels"), levels)
            if self.change == 0 or any(key in thing.keys() for key in core.lod.LISTS):
                settings["LodLevels"] = levels
                rows = core.lod.expand(settings, min(core.texture_side(thing), 256))
                for column, key in enumerate(("LodTriangles", "LodTextures", "LodColours", "LodDistances")):
                    if rows:
                        core.write(thing, known.entry(key), [float(row[column]) for row in rows])
                    else:
                        core.remove(thing, key)
        return {"FINISHED"}


class AddKind(bpy.types.Operator):
    bl_idname = "bevy_ps2.add_kind"
    bl_label = "Add an object of a kind"
    bl_options = {"REGISTER", "UNDO"}
    kind: bpy.props.StringProperty()

    @classmethod
    def description(cls, context, properties):
        return core.table().kinds.get(properties.kind, {}).get("about") or f"A new object of the kind {properties.kind}"

    def execute(self, context):
        thing = core.add_kind_object(self.kind, context.scene.cursor.location, context)
        for other in context.selected_objects:
            other.select_set(False)
        thing.select_set(True)
        context.view_layer.objects.active = thing
        return {"FINISHED"}


# -- Drawing a panel ---------------------------------------------------------------------
def section(layout, idname, title, open_by_default=True, icon="NONE"):
    """A heading that folds. Returns where its content goes, or None while folded."""
    if hasattr(layout, "panel"):
        header, body = layout.panel(idname, default_closed=not open_by_default)
        header.label(text=title, icon=icon)
        return body
    box = layout.box()
    box.label(text=title, icon=icon)
    return box


def wanted(context, name):
    search = context.window_manager.bevy_ps2_search.strip().lower()
    return not search or search in name.lower()


def value_text(thing, name):
    value = core.python_value(thing[name])
    value = props.plain(value)
    return str(value) if value not in ("", None) else "(none)"


def field_row(layout, context, thing, entry, problems):
    """One field: its editor if the object has a value of its own, otherwise what
    applies and where it comes from, with a button to give it its own."""
    name = entry["name"]
    if not wanted(context, name):
        return
    kind = entry.get("type", "any")
    wrong = problems.get(name, [])
    several = len(targets(context)) > 1
    if name not in thing.keys():
        value, where = core.source_of(thing, entry)
        row = layout.row(align=True)
        quiet = row.row()
        quiet.enabled = False
        quiet.label(text=name, icon="BLANK1")
        quiet.label(text=f"{core.shown(entry, value)}  ·  {where}")
        if kind in ("choice", "object", "mesh", "asset"):
            row.operator(Pick.bl_idname, text="", icon="DOWNARROW_HLT").name = name
        else:
            row.operator(SetField.bl_idname, text="", icon="GREASEPENCIL").name = name
        return
    row = layout.row(align=True)
    row.alert = bool(wrong)
    if entry.get("list"):
        row.label(text=name, icon="DOT")
        row.label(text=value_text(thing, name))
        row.operator(Pick.bl_idname, text="", icon="ADD").name = name
        last = row.operator(Pick.bl_idname, text="", icon="REMOVE")
        last.name, last.clear = name, True
    elif kind in ("choice", "object", "mesh", "asset"):
        row.label(text=name, icon="DOT")
        icon = {"object": "OBJECT_DATA", "mesh": "MESH_DATA"}.get(kind, "DOWNARROW_HLT")
        row.operator(Pick.bl_idname, text=value_text(thing, name), icon=icon).name = name
    elif kind == "flags":
        row.label(text=name, icon="DOT")
        value = int(thing[name]) if isinstance(thing[name], (int, float)) else 0
        choices = entry.get("choices", [])
        grid = row.grid_flow(row_major=True, columns=8 if len(choices) > 6 else len(choices), align=True, even_columns=True)
        for bit, choice in enumerate(choices):
            button = grid.operator(ToggleFlag.bl_idname, text=choice, depress=bool(value >> bit & 1))
            button.name, button.bit = name, bit
    elif kind == "marker":
        row.label(text=name, icon="DOT")
        row.label(text="on", icon="CHECKMARK")
    else:
        row.label(text=name, icon="DOT")
        row.prop(thing, escape(name), text="")
    if several:
        row.operator(CopyField.bl_idname, text="", icon="DUPLICATE").name = name
    row.operator(ResetField.bl_idname, text="", icon="LOOP_BACK").name = name
    if kind == "multiline" and isinstance(thing[name], str) and "\n" in thing[name]:
        for line in thing[name].split("\n")[:6]:
            layout.label(text=line, icon="BLANK1")
    if entry.get("asset") == "texture":
        picture = bpy.data.images.get(os.path.basename(str(thing[name])))
        if picture and picture.preview:
            layout.template_icon(icon_value=picture.preview.icon_id, scale=4.0)
    for message in wrong:
        layout.label(text=message, icon="ERROR")


def grouped(fields):
    """Fields by their heading, in the order the headings first appear."""
    out = {}
    for entry in fields:
        out.setdefault(entry.get("group", ""), []).append(entry)
    return out


def draw_header(layout, context):
    state = core.State
    known = core.table()
    row = layout.row(align=True)
    if state.path:
        row.label(text=f"{known.game or 'game'}: {len(known.kinds)} kinds, list read {state.read_at}", icon="FILE_TICK")
    else:
        row.label(text="No game's list: the engine's own properties only", icon="INFO")
    row.operator(Reload.bl_idname, text="", icon="FILE_REFRESH")
    if state.error:
        layout.label(text=state.error, icon="ERROR")


def draw_role(layout, context, thing):
    body = section(layout, "bevy_ps2_role", "Role", icon="OUTLINER_COLLECTION")
    if body is None:
        return
    column = body.column(align=True)
    home = core.home_collection(thing)
    if home:
        # (Through a plain collection inside it, the object is a part of the same file.)
        direct = [c.name for c in thing.users_collection]
        through = "" if home.name in direct else f" (through {', '.join(direct)})"
        column.label(text=f"In {home.name}{through}: {core.ROLE_TEXT[core.role_of(home.name)[0]]}")
    else:
        inside = ", ".join(c.name for c in thing.users_collection) or "no collection"
        column.label(text=f"In {inside}: not exported", icon="ERROR")
    base = core.coarser_base(thing.name)
    if base:
        column.label(text=f"A coarser version of '{base[0]}' (level {base[1]}), by its name")
    if thing.instance_type == "COLLECTION" and thing.instance_collection:
        if core.brings_model(thing, thing.instance_collection):
            column.label(text=f"Shown as {thing.instance_collection.name}, which its kind loads in the game")
        else:
            column.label(text=f"A copy of {thing.instance_collection.name}")
            column.label(text="Fields set here are this copy's own; the rest are the prop's")
    if home and core.prop_root(home) == thing and core.role_of(home.name)[0] in ("prop", "character"):
        column.label(text=f"The root of {home.name}: its values are every copy's defaults")
    manager = context.window_manager
    row = column.row()
    row.alignment = "LEFT"
    row.prop(manager, "bevy_ps2_role_tools", text="Change", icon="TRIA_DOWN" if manager.bevy_ps2_role_tools else "TRIA_RIGHT", emboss=False)
    if not manager.bevy_ps2_role_tools:
        return
    active = context.collection
    if active and active != context.scene.collection:
        column.label(text=f"Make the collection {active.name}:")
        row = column.row(align=True)
        for prefix, label in (("LVL_", "Level"), ("COL_", "Collision"), ("PROP_", "Prop"), ("CH_", "Character"), ("DEV_", "Dev only")):
            row.operator(SetRole.bl_idname, text=label, depress=active.name.startswith(prefix)).prefix = prefix
    if thing.type == "MESH":
        column.operator(AddCoarser.bl_idname, icon="MOD_DECIM")


def draw_kind(layout, context, thing, problems):
    known = core.table()
    name = known.kind_property
    kind = core.kind_for_fields(thing)
    if not known.kinds and name not in thing.keys():
        return
    own = core.kind_of(thing)
    made = kind is not None and own is None and core.copy_root(thing) is None
    title = f"Handed to each {kind} it makes" if made else f"Kind: {kind}" if kind else "Kind"
    body = section(layout, "bevy_ps2_kind", title, icon="SCRIPT")
    if body is None:
        return
    if not made:
        row = body.row(align=True)
        row.alert = bool(problems.get(name))
        row.label(text=name, icon="DOT" if own else "BLANK1")
        row.operator(Pick.bl_idname, text=own or (f"{kind}  ·  the prop's" if kind else "(none)"), icon="DOWNARROW_HLT").name = name
        if own:
            row.operator(ResetField.bl_idname, text="", icon="X").name = name
    for message in problems.get(name, []):
        body.label(text=message, icon="ERROR")
    described = known.kinds.get(kind)
    if not described:
        return
    if described.get("about") and not made:
        body.label(text=described["about"], icon="INFO")
    for group, fields in grouped(described.get("fields", [])).items():
        target = body
        if group:
            in_use = any(field["name"] in thing.keys() for field in fields)
            target = section(body, f"bevy_ps2_kind_{kind}_{group}", group.replace("/", "  ›  "), open_by_default=in_use or True)
            if target is None:
                continue
        column = target.column(align=True)
        for entry in fields:
            field_row(column, context, thing, entry, problems)


def draw_properties(layout, context, thing, problems):
    """The engine's and the game's properties the object has, under their headings."""
    known = core.table()
    kind_fields = {f["name"] for f in known.kinds.get(core.kind_for_fields(thing) or "", {}).get("fields", [])}
    mains = [e for e in known.properties.values() if not e.get("companion_of") and e["name"] != known.kind_property and not e.get("lod") and not e.get("automatic")]
    for group, entries in grouped(mains).items():
        used = [e for e in entries if e["name"] in thing.keys() and e["name"] not in kind_fields]
        if not used or group == "Levels of detail":
            continue
        body = section(layout, f"bevy_ps2_group_{group}", group or "The game's own", icon="PROPERTIES")
        if body is None:
            continue
        for entry in used:
            column = body.column(align=True)
            field_row(column, context, thing, entry, problems)
            for beside in known.properties.values():
                if entry["name"] in core.beside(beside):
                    field_row(column, context, thing, beside, problems)
            if entry.get("arrives_with"):
                column.label(text=f"Not in the engine yet: arrives with {entry['arrives_with']}", icon="TIME")
            elif entry.get("reads") == "game" and not entry.get("registered") and core.State.path:
                column.label(text=f"This game does not read it. In Rust: {entry.get('register', '')}", icon="ERROR")
            if entry.get("type") != "any":
                column.operator(RemoveProperty.bl_idname, text=f"Remove {entry['name']}", icon="X").name = entry["name"]


def draw_unknown(layout, context, thing, problems):
    known = core.table()
    kind = core.kind_for_fields(thing)
    events = [key for key in thing.keys() if known.is_pattern(key)]
    odd = [key for key in thing.keys() if not known.is_pattern(key) and known.entry(key, kind) is None and key != "InstanceOf"]
    if events:
        body = section(layout, "bevy_ps2_events", "Animation events", icon="ACTION")
        if body is not None:
            body.label(text="Event.<animation>.<name> = seconds into the animation")
            for key in events:
                body.prop(thing, escape(key), text=key)
    kind_fields = {f["name"] for f in known.kinds.get(kind or "", {}).get("fields", [])}
    stray = [key for key in thing.keys() if key in known.fields and key not in known.properties and key not in kind_fields and not known.is_pattern(key)]
    if stray:
        body = section(layout, "bevy_ps2_stray", "Fields of a kind this object is not", icon="INFO")
        if body is not None:
            for key in stray:
                owners = ", ".join(name for name, one in known.kinds.items() if any(f["name"] == key for f in one.get("fields", [])))
                row = body.row(align=True)
                row.label(text=f"{key} = {value_text(thing, key)}  ·  a field of {owners}: nothing reads it here")
                row.operator(ResetField.bl_idname, text="", icon="X").name = key
    if odd:
        body = section(layout, "bevy_ps2_unknown", "Not known to the game", icon="ERROR")
        if body is None:
            return
        for key in odd:
            row = body.row(align=True)
            row.alert = True
            row.label(text=f"{key} = {value_text(thing, key)}")
            suggestion = known.suggest(key)
            if suggestion:
                rename = row.operator(RenameProperty.bl_idname, text=f"→ {suggestion}")
                rename.old, rename.new = key, suggestion
            row.operator(ResetField.bl_idname, text="", icon="X").name = key


def draw_lod(layout, context, thing, problems):
    known = core.table()
    if thing.type != "MESH" or "LodLevels" not in known.properties:
        return
    in_use = any(key in thing.keys() for key in core.lod.KEYS + ("LodDistance",))
    # (A heading remembers whether it was folded by its name: one name for objects that
    # use it, another for those that do not, so that it is open exactly where in use.)
    body = section(layout, "bevy_ps2_lod_used" if in_use else "bevy_ps2_lod", "Levels of detail", open_by_default=in_use, icon="MOD_DECIM")
    if body is None:
        return
    column = body.column(align=True)
    if core.coarser_base(thing.name):
        field_row(column, context, thing, known.entry("LodDistance"), problems)
        column.label(text="A version made by hand: the converter leaves it as it is", icon="INFO")
        return
    for name in ("NoAutoLod", "LodTopTriangles", "LodTopTexture", "LodLevels"):
        field_row(column, context, thing, known.entry(name), problems)
    settings = core.lod_settings(thing)
    levels = int(settings["LodLevels"])
    row = body.row(align=True)
    row.operator(LodRows.bl_idname, text="Level", icon="ADD").change = 1
    row.operator(LodRows.bl_idname, text="Level", icon="REMOVE").change = -1
    row.operator(LodRows.bl_idname, text="Edit rows", icon="GREASEPENCIL").change = 0
    if levels:
        rows = core.lod.expand(dict(settings), min(core.texture_side(thing), 256))
        grid = body.column(align=True)
        head = grid.row(align=True)
        for title in ("", "Triangles", "Texture", "Colours", "Distance"):
            head.label(text=title)
        for level in range(levels):
            line = grid.row(align=True)
            line.label(text=f"_LOD{level + 1}")
            for column_number, key in enumerate(("LodTriangles", "LodTextures", "LodColours", "LodDistances")):
                if key in thing.keys() and hasattr(thing[key], "__len__") and len(thing[key]) > level:
                    line.prop(thing, escape(key), index=level, text="")
                else:
                    quiet = line.row()
                    quiet.enabled = False
                    quiet.label(text=f"{rows[level][column_number]:g}")
        for key in core.lod.LISTS:
            for message in problems.get(key, []):
                body.label(text=message, icon="ERROR")
    body.operator(PreviewLevels.bl_idname, icon="VIEWZOOM")
    for line in context.window_manager.bevy_ps2_preview.split("\n"):
        if line.startswith(thing.name + ":") or (line and context.window_manager.bevy_ps2_preview.startswith(thing.name + ":")):
            body.label(text=line)


def draw_material(layout, context, thing):
    material = thing.active_material
    if material is None:
        return
    body = section(layout, "bevy_ps2_material", f"Material: {material.name}", open_by_default=False, icon="MATERIAL")
    if body is None:
        return
    column = body.column(align=True)
    column.label(text="Read from the material itself, not from properties:")
    nodes = material.node_tree.nodes if material.use_nodes and material.node_tree else []
    baked = any(node.type == "EMISSION" for node in nodes)
    column.label(text=f"Baked (shown as painted): {'yes' if baked else 'no'}  ·  an Emission shader")
    column.label(text=f"Both sides drawn: {'no' if material.use_backface_culling else 'yes'}  ·  Settings › Backface Culling")
    method = getattr(material, "surface_render_method", getattr(material, "blend_method", ""))
    column.label(text=f"See-through: {str(method).title()}  ·  Settings › Render Method")
    pictures = [node.image.name for node in nodes if node.type == "TEX_IMAGE" and node.image]
    column.label(text=f"Texture: {', '.join(pictures) or 'none'}  ·  the Image Texture node")


def draw_object(layout, context):
    draw_header(layout, context)
    thing = context.object
    if thing is None:
        layout.label(text="Select an object")
        return
    several = len(targets(context))
    if several > 1:
        layout.label(text=f"{several} objects selected: buttons act on all, fields show {thing.name}", icon="INFO")
    layout.prop(context.window_manager, "bevy_ps2_search", text="", icon="VIEWZOOM")
    names = {o.name for o in context.scene.objects}
    mine = core.extras(thing)
    mine.pop("InstanceOf", None)
    problems = {}
    for problem in props.check_object(mine, core.table(), names):
        problems.setdefault(problem.name, []).append(problem.message)
    draw_role(layout, context, thing)
    draw_kind(layout, context, thing, problems)
    draw_properties(layout, context, thing, problems)
    draw_unknown(layout, context, thing, problems)
    layout.menu(AddMenu.bl_idname, icon="ADD")
    draw_lod(layout, context, thing, problems)
    draw_material(layout, context, thing)


def draw_game(layout, context):
    scene, manager = context.scene, context.window_manager
    draw_header(layout, context)
    column = layout.column(align=True)
    column.prop(scene, "bevy_ps2_list", text="List")
    found = core.list_path(scene)
    if not scene.bevy_ps2_list:
        column.label(text=f"Found by itself: {bpy.path.relpath(found) if found and bpy.data.filepath else found or 'none (save the .blend inside the game)'}")
    column.prop(scene, "bevy_ps2_assets", text="Assets")
    if not scene.bevy_ps2_assets:
        folder = core.assets_folder(scene)
        column.label(text=f"Found by itself: {bpy.path.relpath(folder) if folder and bpy.data.filepath else folder or 'none'}")
    layout.prop(manager, "bevy_ps2_hints", text="Hints in the 3D view (distances, references, kinds)")
    row = layout.row(align=True)
    row.operator(Export.bl_idname, icon="EXPORT")
    row.operator(MarkCopies.bl_idname, icon="OUTLINER_OB_GROUP_INSTANCE")
    body = section(layout, "bevy_ps2_exports", "What is exported", open_by_default=False, icon="OUTLINER_COLLECTION")
    if body is not None:
        column = body.column(align=True)
        for collection in bpy.data.collections:
            role, folder = core.role_of(collection.name)
            column.label(text=f"{collection.name}  →  " + (f"assets/{folder}/{collection.name}.glb" if folder else "not exported"))
        options = core.table().content.get("export") or {}
        column.label(text="glTF settings: " + ", ".join(f"{key[7:] if key.startswith('export_') else key}={value}" for key, value in options.items()))
    path = os.path.join(core.assets_folder(scene), "lod.toml")
    if os.path.isfile(path):
        body = section(layout, "bevy_ps2_lodtoml", "The game's level-of-detail settings (assets/lod.toml)", open_by_default=False, icon="MOD_DECIM")
        if body is not None:
            for line in open(path, encoding="utf-8").read().splitlines()[:40]:
                if line.strip() and not line.strip().startswith("#"):
                    body.label(text=line)
    row = layout.row(align=True)
    row.operator(CheckScene.bl_idname, icon="CHECKMARK")
    if any(item.fix and item.fix not in ("stamp", "prefix") for item in manager.bevy_ps2_findings):
        row.operator(FixRenamed.bl_idname, icon="SORTALPHA")
    if manager.bevy_ps2_checked:
        layout.label(text=manager.bevy_ps2_checked)
    column = layout.column(align=True)
    for item in manager.bevy_ps2_findings:
        row = column.row(align=True)
        row.alert = item.level == "error"
        icon = {"error": "CANCEL", "warning": "ERROR"}.get(item.level, "INFO")
        row.operator(SelectFinding.bl_idname, text=item.thing, icon=icon).thing = item.thing
        column.label(text=item.message, icon="BLANK1")


class AddMenu(bpy.types.Menu):
    bl_idname = "BEVYPS2_MT_add"
    bl_label = "Add a property"

    def draw(self, context):
        known = core.table()
        thing = context.object
        row = self.layout.row()
        mains = [e for e in known.properties.values() if not e.get("companion_of") and e["name"] != known.kind_property and not e.get("automatic") and e.get("type") != "any"]
        for group, entries in grouped(mains).items():
            column = row.column()
            column.label(text=group or "The game's own")
            for entry in entries:
                line = column.row()
                line.enabled = thing is not None and entry["name"] not in thing.keys()
                later = "  (later)" if entry.get("arrives_with") else ""
                line.operator(AddProperty.bl_idname, text=entry["name"] + later).name = entry["name"]


class KindsMenu(bpy.types.Menu):
    bl_idname = "BEVYPS2_MT_kinds"
    bl_label = "bevy-ps2"

    def draw(self, context):
        kinds = core.table().kinds
        if not kinds:
            self.layout.label(text="The game has no kinds (or no list is loaded)")
        groups = {}
        for name, kind in sorted(kinds.items()):
            groups.setdefault(kind.get("group", ""), []).append(name)
        for group, names in sorted(groups.items()):
            if group:
                self.layout.label(text=group)
            for name in names:
                icon = "OUTLINER_OB_GROUP_INSTANCE" if bpy.data.collections.get(kinds[name].get("model", "") or "\0") else "EMPTY_DATA"
                self.layout.operator(AddKind.bl_idname, text=name, icon=icon).kind = name


def add_menu(self, context):
    self.layout.menu(KindsMenu.bl_idname, icon="SCRIPT")


class ObjectPanelView(bpy.types.Panel):
    bl_idname = "BEVYPS2_PT_object_view"
    bl_label = "Object"
    bl_space_type = "VIEW_3D"
    bl_region_type = "UI"
    bl_category = "bevy-ps2"

    def draw(self, context):
        draw_object(self.layout, context)


class GamePanelView(bpy.types.Panel):
    bl_idname = "BEVYPS2_PT_game_view"
    bl_label = "Scene / Game"
    bl_space_type = "VIEW_3D"
    bl_region_type = "UI"
    bl_category = "bevy-ps2"
    bl_options = {"DEFAULT_CLOSED"}

    def draw(self, context):
        draw_game(self.layout, context)


class ObjectPanelProperties(bpy.types.Panel):
    bl_idname = "BEVYPS2_PT_object_properties"
    bl_label = "bevy-ps2"
    bl_space_type = "PROPERTIES"
    bl_region_type = "WINDOW"
    bl_context = "object"

    def draw(self, context):
        draw_object(self.layout, context)


class GamePanelProperties(bpy.types.Panel):
    bl_idname = "BEVYPS2_PT_game_properties"
    bl_label = "bevy-ps2"
    bl_space_type = "PROPERTIES"
    bl_region_type = "WINDOW"
    bl_context = "scene"

    def draw(self, context):
        draw_game(self.layout, context)


# -- Hints in the 3D view -------------------------------------------------------------------
RING_COLOURS = {"Spawner": (0.3, 0.9, 0.4, 0.9), "Levels of detail": (0.4, 0.7, 1.0, 0.9), "Distances": (1.0, 0.8, 0.3, 0.9),
                "Senses": (1.0, 0.4, 0.4, 0.9), "Collision": (0.9, 0.4, 0.9, 0.9), "Hits": (1.0, 0.3, 0.2, 0.9)}
_labels = []  # (world place, text, colour) of this frame, for the text pass


def hint_shapes(thing, known):
    """What to draw for one object: rings as (radius, colour, label), a cone as
    (range, half angle), and lines to the objects it names."""
    return hint_shapes_and_strokes(thing, known)[:3]


def local_strokes(thing, entry, value):
    """The outlines a property draws in the object's own space, as lists of points
    (Blender's axes: the game's -z, the way a hit area reaches, is +Y here): a hit
    area's capsule or box, a ground probe's line down."""
    hint = entry.get("hint")
    number = lambda name, default: float(thing.get(name, default)) if isinstance(thing.get(name, default), (int, float)) else default
    circle = lambda centre, radius, across: [tuple(centre[i] + radius * (math.cos(a) * across[0][i] + math.sin(a) * across[1][i]) for i in range(3))
                                             for a in (math.tau * step / 24 for step in range(25))]
    X, Y, Z = (1.0, 0.0, 0.0), (0.0, 1.0, 0.0), (0.0, 0.0, 1.0)
    if hint == "capsule" and isinstance(value, (int, float)):
        half = props.plain(core.python_value(thing["HitHalf"])) if "HitHalf" in thing.keys() else None
        if isinstance(half, list) and len(half) == 3 and any(half):
            x, y, z = (abs(float(v)) for v in half)
            corners = lambda z: [(-x, -y, z), (x, -y, z), (x, y, z), (-x, y, z), (-x, -y, z)]
            return [corners(-z), corners(z)] + [[(sx, sy, -z), (sx, sy, z)] for sx in (-x, x) for sy in (-y, y)]
        radius, length = float(value), max(number("HitLength", 0.0), 0.0)
        far = (0.0, length, 0.0)
        strokes = [circle((0.0, 0.0, 0.0), radius, (X, Z)), circle(far, radius, (X, Z)),
                   circle((0.0, 0.0, 0.0), radius, (X, Y)), circle((0.0, 0.0, 0.0), radius, (Y, Z))]
        if length > 0.0:
            strokes += [circle(far, radius, (X, Y)), circle(far, radius, (Y, Z))]
            strokes += [[(sx * radius, 0.0, sz * radius), (sx * radius, length, sz * radius)] for sx, sz in ((1, 0), (-1, 0), (0, 1), (0, -1))]
        return strokes
    if hint == "drop" and isinstance(value, (int, float)):
        lift = number("Lift", known_default(entry, "Lift", 0.5))
        return [[(0.0, 0.0, lift), (0.0, 0.0, lift - float(value))], [(-0.1, 0.0, lift - float(value)), (0.1, 0.0, lift - float(value))],
                [(0.0, -0.1, lift - float(value)), (0.0, 0.1, lift - float(value))]]
    return []


def known_default(entry, name, otherwise):
    other = core.table().properties.get(name, {})
    return other.get("default", otherwise) if entry["name"] in core.beside(other) else otherwise


def hint_shapes_and_strokes(thing, known):
    """`hint_shapes`, and fourth the outlines in the object's own space as
    (points, colour)."""
    rings, cones, lines, strokes = [], [], [], []
    kind = core.kind_for_fields(thing)
    for name in thing.keys():
        entry = known.entry(name, kind)
        if entry is None:
            continue
        value = props.plain(core.python_value(thing[name]))
        colour = RING_COLOURS.get(entry.get("group", ""), (0.9, 0.9, 0.9, 0.9))
        ringed = entry.get("ring") or (entry.get("unit") == "metres" and entry.get("from") != "engine")
        if ringed and isinstance(value, (int, float)) and not isinstance(value, bool) and value > 0:
            rings.append((float(value), colour, f"{name} {value:g} m"))
        elif ringed and isinstance(value, list):
            for level, distance in enumerate(value, 1):
                if isinstance(distance, (int, float)) and distance > 0:
                    rings.append((float(distance), colour, f"_LOD{level} {distance:g} m"))
        strokes += [(points, colour) for points in local_strokes(thing, entry, value)]
        if entry.get("cone_of") and isinstance(value, (int, float)):
            reach = thing.get(entry["cone_of"], known.entry(entry["cone_of"], kind).get("default", 10.0))
            cones.append((float(reach), math.radians(float(value))))
        if entry.get("type") in ("object", "mesh"):
            for target in props.list_of(value) or []:
                other = bpy.data.objects.get(target) if isinstance(target, str) else None
                if other:
                    lines.append((other, name))
    # (A viewer with only its usual numbers still has a range and a cone.)
    for main in ("LineOfSight", "LookFor"):
        entry = known.entry(main, kind) if main in thing.keys() else None
        if entry is None or entry is not known.properties.get(main):
            continue
        colour = RING_COLOURS["Senses"]
        reach = known.properties.get("Range", {}).get("default", 20.0)
        if "Range" not in thing.keys():
            rings.append((float(reach), colour, f"Range {reach:g} m"))
        if "Cone" not in thing.keys():
            cones.append((float(thing.get("Range", reach)), math.radians(known.properties.get("Cone", {}).get("default", 60.0))))
    return rings, cones, lines, strokes


def draw_hints_3d():
    context = bpy.context
    if not getattr(context.window_manager, "bevy_ps2_hints", False):
        return
    import gpu
    from gpu_extras.batch import batch_for_shader
    from mathutils import Vector

    known = core.table()
    shader = gpu.shader.from_builtin("UNIFORM_COLOR")
    gpu.state.blend_set("ALPHA")
    gpu.state.line_width_set(1.5)
    _labels.clear()

    def strip(points, colour, kind="LINE_STRIP"):
        shader.uniform_float("color", colour)
        batch_for_shader(shader, kind, {"pos": points}).draw(shader)

    for thing in list(context.selected_objects)[:50]:
        at = thing.matrix_world.translation
        rings, cones, lines, strokes = hint_shapes_and_strokes(thing, known)
        for points, colour in strokes:
            strip([thing.matrix_world @ Vector(point) for point in points], colour)
        for radius, colour, label in rings:
            circle = [at + Vector((math.cos(a) * radius, math.sin(a) * radius, 0.0)) for a in (math.tau * step / 48 for step in range(49))]
            strip(circle, colour)
            _labels.append((at + Vector((radius * 0.7071, radius * 0.7071, 0.0)), label, colour))
        forward = thing.matrix_world.to_3x3() @ Vector((0.0, 1.0, 0.0))
        heading = math.atan2(forward.y, forward.x)
        for reach, half in cones:
            arc = [at + Vector((math.cos(heading + a) * reach, math.sin(heading + a) * reach, 0.0)) for a in (-half + 2 * half * step / 24 for step in range(25))]
            strip([at] + arc + [at], (1.0, 0.4, 0.4, 0.9))
        for other, label in lines:
            strip([at, other.matrix_world.translation], (1.0, 1.0, 1.0, 0.8), "LINES")
            _labels.append(((at + other.matrix_world.translation) / 2, label, (1.0, 1.0, 1.0, 1.0)))
    for thing in list(context.visible_objects)[:300]:
        kind = core.kind_of(thing)
        spawns = thing.get("Spawner")
        if kind or isinstance(spawns, str):
            colour = (*known.kinds.get(kind or spawns, {}).get("color", (1.0, 1.0, 1.0)), 1.0)
            _labels.append((thing.matrix_world.translation.copy(), kind or f"Spawner: {spawns}", colour))
    gpu.state.blend_set("NONE")


def draw_hints_text():
    context = bpy.context
    if not getattr(context.window_manager, "bevy_ps2_hints", False) or not _labels:
        return
    import blf
    from bpy_extras.view3d_utils import location_3d_to_region_2d

    region, view = context.region, context.region_data
    if region is None or view is None:
        return
    blf.size(0, 11.0 * context.preferences.system.ui_scale)
    for place, text, colour in _labels:
        point = location_3d_to_region_2d(region, view, place)
        if point is not None:
            blf.position(0, point.x + 6, point.y + 6, 0)
            blf.color(0, *colour)
            blf.draw(0, text)


# -- Keeping up with the list, and with the file -----------------------------------------------
def watch():
    """Every second and a half: has the list file changed? Stops while there is none."""
    try:
        scene = bpy.context.scene
    except AttributeError:
        return 1.5
    if not core.list_path(scene):
        if core.State.path:
            core.reload(scene)
            redraw()
        return None
    if core.reload(scene, force=False):
        redraw()
    return 1.5


def start_watching():
    if not bpy.app.timers.is_registered(watch):
        bpy.app.timers.register(watch, first_interval=1.5, persistent=True)


@bpy.app.handlers.persistent
def on_load(_file=None, _other=None):
    core.State.table = None
    start_watching()


@bpy.app.handlers.persistent
def on_save(_file=None, _other=None):
    core.stamp_instances(bpy.context.scene)


def path_changed(self, context):
    core.reload(context.scene)
    start_watching()


CLASSES = (Reload, SetField, ResetField, CopyField, Pick, ToggleFlag, AddProperty, RemoveProperty, RenameProperty, Finding,
           CheckScene, SelectFinding, FixRenamed, MarkCopies, Export, SetRole, AddCoarser, PreviewLevels, LodRows, AddKind,
           AddMenu, KindsMenu, ObjectPanelView, GamePanelView, ObjectPanelProperties, GamePanelProperties)
_handles = []


def register():
    for one in CLASSES:
        bpy.utils.register_class(one)
    bpy.types.Scene.bevy_ps2_list = bpy.props.StringProperty(
        name="List of properties", subtype="FILE_PATH", update=path_changed,
        description="The game's assets/properties.json. Leave empty to use the one of the game this .blend is saved in")
    bpy.types.Scene.bevy_ps2_assets = bpy.props.StringProperty(
        name="Assets folder", subtype="DIR_PATH",
        description="The game's assets folder, where the export goes. Leave empty to use the list file's own folder")
    manager = bpy.types.WindowManager
    manager.bevy_ps2_search = bpy.props.StringProperty(name="Search", description="Show only the properties whose names have this in them", options={"TEXTEDIT_UPDATE"})
    manager.bevy_ps2_hints = bpy.props.BoolProperty(name="Hints", default=True, description="Draw the selected objects' distances as rings, their references as lines, and kinds as labels")
    manager.bevy_ps2_role_tools = bpy.props.BoolProperty(name="Change", description="Show the buttons that give the active collection a role by renaming it, and add a coarser version of the object")
    manager.bevy_ps2_findings = bpy.props.CollectionProperty(type=Finding)
    manager.bevy_ps2_checked = bpy.props.StringProperty()
    manager.bevy_ps2_preview = bpy.props.StringProperty()
    bpy.types.VIEW3D_MT_add.append(add_menu)
    bpy.app.handlers.load_post.append(on_load)
    bpy.app.handlers.save_pre.append(on_save)
    if not bpy.app.background:
        view = bpy.types.SpaceView3D
        _handles.append(view.draw_handler_add(draw_hints_3d, (), "WINDOW", "POST_VIEW"))
        _handles.append(view.draw_handler_add(draw_hints_text, (), "WINDOW", "POST_PIXEL"))
    core.State.table = None
    start_watching()


def unregister():
    if bpy.app.timers.is_registered(watch):
        bpy.app.timers.unregister(watch)
    for handle in _handles:
        bpy.types.SpaceView3D.draw_handler_remove(handle, "WINDOW")
    _handles.clear()
    bpy.app.handlers.load_post.remove(on_load)
    bpy.app.handlers.save_pre.remove(on_save)
    bpy.types.VIEW3D_MT_add.remove(add_menu)
    for name in ("bevy_ps2_role_tools", "bevy_ps2_search", "bevy_ps2_hints", "bevy_ps2_findings", "bevy_ps2_checked", "bevy_ps2_preview"):
        delattr(bpy.types.WindowManager, name)
    del bpy.types.Scene.bevy_ps2_list
    del bpy.types.Scene.bevy_ps2_assets
    for one in reversed(CLASSES):
        bpy.utils.unregister_class(one)
