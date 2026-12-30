"""Raincheck LiveMesh for Maya: preview rigged and static mesh edits live in
Raincheck Viewer, without saving or uploading. Maya 2022 and later (Python 3).

Open the window with:

    import raincheck_live_maya
    raincheck_live_maya.show()
"""

VERSION = "0.5.2"


def show():
    from . import ui
    return ui.show()
