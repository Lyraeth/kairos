import Gio from 'gi://Gio';
import GLib from 'gi://GLib';
import Shell from 'gi://Shell';

import { Extension } from 'resource:///org/gnome/shell/extensions/extension.js';
import * as Main from 'resource:///org/gnome/shell/ui/main.js';

import { KairosPanel } from './panel.js';

const objectPath = '/org/gnome/Shell/Extensions/Kairos';

// The agent sends every few seconds, so a longer silence means it stopped.
const silenceSeconds = 20;

const interfaceXml = `
<node>
    <interface name="org.gnome.Shell.Extensions.Kairos">
        <method name="GetFocusedApp">
            <arg type="s" direction="out" name="id"/>
            <arg type="s" direction="out" name="name"/>
            <arg type="x" direction="out" name="since"/>
        </method>
        <method name="ShowPanel">
            <arg type="s" direction="in" name="panel"/>
        </method>
    </interface>
</node>`;

export default class KairosExtension extends Extension {
    enable() {
        this._tracker = Shell.WindowTracker.get_default();
        this._focusChanged = this._tracker.connect('notify::focus-app', () => this._update());
        this._focused = ['', '', 0];
        this._update();

        this._service = Gio.DBusExportedObject.wrapJSObject(interfaceXml, this);
        this._service.export(Gio.DBus.session, objectPath);
    }

    disable() {
        this._service.unexport();
        this._service = null;
        this._hidePanel();
        this._tracker.disconnect(this._focusChanged);
        this._tracker = null;
        this._focused = null;
    }

    GetFocusedApp() {
        return this._focused;
    }

    /** Takes everything the agent wants to show, as JSON. */
    ShowPanel(json) {
        const panel = JSON.parse(json);

        if (!this._panel) {
            this._panel = new KairosPanel();
            Main.panel.addToStatusArea(this.uuid, this._panel);
        }
        this._panel.update(panel);

        if (this._silence) GLib.source_remove(this._silence);
        this._silence = GLib.timeout_add_seconds(GLib.PRIORITY_DEFAULT, silenceSeconds, () => {
            this._silence = null;
            this._hidePanel();
            return GLib.SOURCE_REMOVE;
        });
    }

    _hidePanel() {
        if (this._silence) GLib.source_remove(this._silence);
        this._silence = null;
        this._panel?.destroy();
        this._panel = null;
    }

    _update() {
        const [id, name] = this._identify(this._tracker.focus_app);

        if (id !== this._focused[0]) this._focused = [id, name, Math.floor(Date.now() / 1000)];
    }

    _identify(app) {
        if (!app) return ['', ''];

        // Without a desktop file, the shell may name the app after its window title...
        if (app.is_window_backed()) {
            const wmClass = app.get_windows()[0]?.get_wm_class() ?? '';
            return [wmClass, wmClass];
        }

        return [app.get_id(), app.get_name()];
    }
}
