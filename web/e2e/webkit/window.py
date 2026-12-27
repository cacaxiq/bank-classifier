"""A WebKit window without bars, for WebKitWebDriver: it can be as narrow as a
phone, and its scrollbars take room, as on a Mac with a mouse."""
import os

os.environ["GTK_OVERLAY_SCROLLING"] = "0"
import gi

gi.require_version("Gtk", "3.0")
gi.require_version("WebKit2", "4.1")
from gi.repository import Gtk, WebKit2

context = WebKit2.WebContext.new_ephemeral()
context.set_automation_allowed(True)


def new_view(_session):
    window = Gtk.Window()
    view = WebKit2.WebView(web_context=context, is_controlled_by_automation=True)
    window.add(view)
    window.set_default_size(1280, 720)
    window.show_all()
    return view


def started(_context, session):
    info = WebKit2.ApplicationInfo.new()
    info.set_name("bank-classifier")
    info.set_version(WebKit2.get_major_version(), WebKit2.get_minor_version(), WebKit2.get_micro_version())
    session.set_application_info(info)
    session.connect("create-web-view", new_view)


context.connect("automation-started", started)
Gtk.main()
