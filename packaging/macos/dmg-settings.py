# dmgbuild settings for the macOS disk image: the app on the left, a link to
# /Applications on the right, and the background from make_dmg_background.py.
#
# Used by packaging/package.sh:
#   dmgbuild -s packaging/macos/dmg-settings.py -D app=<.app> -D background=<.tiff> "ASCII Circuit" <out.dmg>
# Positions are icon centres in points and must match make_dmg_background.py.
import os.path

app = defines["app"]  # noqa: F821 (provided by dmgbuild)
app_name = os.path.basename(app)

format = "UDZO"
filesystem = "HFS+"
files = [app]
symlinks = {"Applications": "/Applications"}
hide_extension = [app_name]

background = defines["background"]  # noqa: F821
icon = os.path.join(app, "Contents", "Resources", "AppIcon.icns")  # icon of the mounted disk
window_rect = ((200, 120), (640, 400))
default_view = "icon-view"
show_status_bar = False
show_tab_view = False
show_toolbar = False
show_pathbar = False
show_sidebar = False

icon_size = 128
text_size = 13
arrange_by = None
icon_locations = {
    app_name: (170, 185),
    "Applications": (470, 185),
}
