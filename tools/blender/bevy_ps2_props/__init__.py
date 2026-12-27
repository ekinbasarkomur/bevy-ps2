"""bevy-ps2 properties: one panel in Blender for everything a bevy-ps2 game reads from
a .blend: what kind of thing an object is and its fields, the engine's own properties,
levels of detail, the roles names give, and the export.

It reads the list a game's build writes (assets/properties.json: the kinds and
properties registered in Rust, and the engine's own), and writes nothing but ordinary
custom properties: the same as typing them by hand, so a file made with the add-on
opens, exports and converts the same without it. Blender never changes the game's code.

docs/workflow/ in the bevy-ps2 repository explains it. MIT licence.
"""

bl_info = {
    "name": "bevy-ps2 properties",
    "author": "bevy-ps2 contributors",
    "version": (0, 1, 0),
    "blender": (4, 2, 0),
    "location": "3D View > Sidebar > bevy-ps2, and Properties > Object",
    "description": "Kinds, typed properties, levels of detail and export for bevy-ps2 games",
    "category": "Object",
}


def register():
    from . import ui

    ui.register()


def unregister():
    from . import ui

    ui.unregister()
