//! Shared Gloam brand and Solar glyphs.

use rune::Icon;

macro_rules! glyph {
    ($name:ident, $file:literal) => {
        pub(crate) static $name: Icon = Icon {
            name: concat!("glo-", $file),
            view: 24.0,
            body: include_str!(concat!("../../assets/gloam/icons/", $file, ".svg")),
        };
    };
}

glyph!(ACCESSIBILITY, "accessibility");
glyph!(ANNOTATE, "annotate");
glyph!(ARROW_RIGHT, "arrow-right");
glyph!(ARROW_TOOL, "arrow-tool");
glyph!(ARROW_UP, "arrow-up");
glyph!(ARROW_UP_RIGHT, "arrow-up-right");
glyph!(BELL, "bell");
glyph!(BLUETOOTH, "bluetooth");
glyph!(BOOK, "book");
glyph!(BOX_TOOL, "box-tool");
glyph!(CALENDAR, "calendar");
glyph!(CALL, "call");
glyph!(CAMERA, "camera");
glyph!(CAPTURE_AREA, "capture-area");
glyph!(CAPTURE_SCREEN, "capture-screen");
glyph!(CAPTURE_WINDOW, "capture-window");
glyph!(CHECK, "check");
glyph!(CHECKBOX, "checkbox");
glyph!(CHECKBOX_CHECKED, "checkbox-checked");
glyph!(CHEVRON_DOWN, "chevron-down");
#[cfg(all(hex_capture, target_os = "macos"))]
glyph!(CHEVRON_GRABBER_VERTICAL, "chevron-grabber-vertical");
glyph!(CHEVRON_RIGHT, "chevron-right");
glyph!(CHEVRON_UP, "chevron-up");
glyph!(CIRCLE, "circle");
glyph!(CIRCLE_X, "circle-x");
glyph!(CLOCK, "clock");
glyph!(CLOSE, "close");
glyph!(COPY, "copy");
glyph!(CROP_TOOL, "crop-tool");
glyph!(DANGER, "danger");
glyph!(DOCK, "dock");
glyph!(ERASER, "eraser");
glyph!(EYE, "eye");
glyph!(EYE_OFF, "eye-off");
glyph!(FOLDER, "folder");
glyph!(GENERAL, "general");
glyph!(GLOBE, "globe");
glyph!(GRIP, "grip");
glyph!(HAND, "hand");
glyph!(HISTORY, "history");
glyph!(KEYBOARD, "keyboard");
glyph!(LABS, "labs");
glyph!(LANGUAGES, "languages");
glyph!(LIST, "list");
glyph!(LOCK, "lock");
glyph!(LOCK_OPEN, "lock-open");
glyph!(MARK, "mark");
glyph!(MEETINGS, "meetings");
glyph!(MICROPHONE, "microphone");
glyph!(MIC_OFF, "mic-off");
glyph!(MINUS, "minus");
glyph!(MODES, "modes");
glyph!(MONITOR, "monitor");
glyph!(MORE, "more");
glyph!(MOUSE, "mouse");
glyph!(MUTE, "mute");
glyph!(NEWS, "news");
glyph!(OUTPUT, "output");
glyph!(PANEL, "panel");
glyph!(PASTE, "paste");
glyph!(PAUSE, "pause");
glyph!(PEN, "pen");
glyph!(PHONE, "phone");
#[cfg(all(hex_capture, target_os = "macos"))]
glyph!(PHOTO, "photo");
glyph!(PLAY, "play");
glyph!(PLUS, "plus");
glyph!(POWER, "power");
glyph!(RECORD, "record");
glyph!(REDO, "redo");
glyph!(REFRESH, "refresh");
glyph!(SEARCH, "search");
glyph!(SELECT, "select");
glyph!(SIDE, "side");
#[cfg(all(hex_capture, target_os = "macos"))]
glyph!(SLIDERS, "sliders");
glyph!(SPARKLES, "sparkles");
glyph!(SPARKLES_OUTLINE, "sparkles-outline");
glyph!(SPEAKER, "speaker");
glyph!(SPEECH_BUBBLE, "speech-bubble");
glyph!(STOP, "stop");
glyph!(TAG, "tag");
glyph!(TERMINAL, "terminal");
glyph!(TEXT_TOOL, "text-tool");
glyph!(TIMER, "timer");
glyph!(TRASH, "trash");
glyph!(UNDO, "undo");
glyph!(VOICE, "voice");
glyph!(VOLUME, "volume");
glyph!(WARNING, "warning");
glyph!(WAVE, "wave");
glyph!(ZAP, "zap");
