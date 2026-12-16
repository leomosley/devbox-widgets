import {Extension} from 'resource:///org/gnome/shell/extensions/extension.js';

export default class HideCursorExtension extends Extension {
    enable() {
        this._tracker = global.backend.get_cursor_tracker();
        this._tracker.inhibit_cursor_visibility();
    }

    disable() {
        this._tracker.uninhibit_cursor_visibility();
        this._tracker = null;
    }
}
