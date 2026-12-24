import Clutter from 'gi://Clutter';
import Gio from 'gi://Gio';
import GLib from 'gi://GLib';
import GObject from 'gi://GObject';
import St from 'gi://St';

import * as Main from 'resource:///org/gnome/shell/ui/main.js';
import * as PanelMenu from 'resource:///org/gnome/shell/ui/panelMenu.js';
import * as PopupMenu from 'resource:///org/gnome/shell/ui/popupMenu.js';

// Matches the mascot's 18 pixels, so each one stays sharp.
const iconSize = 18;

/** The mascot in the top bar, with a menu that shows what the agent last sent. */
export const KairosPanel = GObject.registerClass(
    class KairosPanel extends PanelMenu.Button {
        _init() {
            super._init(0.5, 'Kairos');

            this._mascot = new St.Icon({ icon_size: iconSize, y_align: Clutter.ActorAlign.CENTER });
            this.add_child(this._mascot);

            this._title = new PopupMenu.PopupMenuItem('', { reactive: false, style_class: 'kairos-title' });
            this._details = new PopupMenu.PopupMenuItem('', { reactive: false, style_class: 'kairos-details' });
            this._open = new PopupMenu.PopupMenuItem('');
            this._pause = new PopupMenu.PopupMenuItem('');

            this._open.connect('activate', () => this._openPage());
            this._pause.connect('activate', () => this._togglePause());

            this.menu.addMenuItem(this._title);
            this.menu.addMenuItem(this._details);
            this.menu.addMenuItem(new PopupMenu.PopupSeparatorMenuItem());
            this.menu.addMenuItem(this._open);
            this.menu.addMenuItem(this._pause);
        }

        update(panel) {
            if (panel.mascot !== this._shown?.mascot) {
                this._mascot.gicon = Gio.BytesIcon.new(new GLib.Bytes(new TextEncoder().encode(panel.mascot)));
            }

            this._title.label.text = panel.title;
            this._details.label.text = panel.details.join('\n');
            this._open.label.text = panel.open_label;
            this._pause.label.text = panel.pause_label;
            this.accessible_name = `Kairos: ${panel.title}`;
            this._shown = panel;
        }

        _openPage() {
            const { address } = this._shown;

            if (/^https?:\/\//.test(address)) {
                Gio.AppInfo.launch_default_for_uri(address, global.create_app_launch_context(0, -1));
            }
        }

        async _togglePause() {
            // The shell often starts without cargo's folder in its PATH.
            const kairos =
                GLib.find_program_in_path('kairos') ??
                GLib.build_filenamev([GLib.get_home_dir(), '.cargo', 'bin', 'kairos']);

            try {
                const command = Gio.Subprocess.new(
                    [kairos, this._shown.is_paused ? 'resume' : 'pause'],
                    Gio.SubprocessFlags.STDOUT_SILENCE | Gio.SubprocessFlags.STDERR_PIPE,
                );
                const [, , problem] = await new Promise((resolve, reject) => {
                    command.communicate_utf8_async(null, null, (_, result) => {
                        try {
                            resolve(command.communicate_utf8_finish(result));
                        } catch (error) {
                            reject(error);
                        }
                    });
                });

                if (!command.get_successful()) throw new Error(problem.trim());
            } catch (error) {
                Main.notifyError('Kairos', error.message);
            }
        }
    },
);
