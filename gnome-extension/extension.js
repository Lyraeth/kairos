import Gio from 'gi://Gio';
import Shell from 'gi://Shell';

import { Extension } from 'resource:///org/gnome/shell/extensions/extension.js';

const objectPath = '/org/gnome/Shell/Extensions/Kairos';

const interfaceXml = `
<node>
    <interface name="org.gnome.Shell.Extensions.Kairos">
        <method name="GetFocusedApp">
            <arg type="s" direction="out" name="id"/>
            <arg type="s" direction="out" name="name"/>
            <arg type="x" direction="out" name="since"/>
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
        this._tracker.disconnect(this._focusChanged);
        this._tracker = null;
        this._focused = null;
    }

    GetFocusedApp() {
        return this._focused;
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
