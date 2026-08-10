/**
 * Keyboard-shortcut normalization, display, and validation utilities.
 */
export class HotkeyUtils {
  // macOS keycode map. Normalized names omit spaces and use CamelCase, such as LeftOption and ArrowUp.
  private static macKeyMap: Record<number, string> = {
    0: 'A',
    1: 'S',
    2: 'D',
    3: 'F',
    4: 'H',
    5: 'G',
    6: 'Z',
    7: 'X',
    8: 'C',
    9: 'V',
    11: 'B',
    12: 'Q',
    13: 'W',
    14: 'E',
    15: 'R',
    16: 'Y',
    17: 'T',
    31: 'O',
    32: 'U',
    34: 'I',
    35: 'P',
    37: 'L',
    38: 'J',
    40: 'K',
    45: 'N',
    46: 'M',
    18: '1',
    19: '2',
    20: '3',
    21: '4',
    23: '5',
    22: '6',
    26: '7',
    28: '8',
    25: '9',
    29: '0',
    36: 'Enter',
    48: 'Tab',
    49: 'Space',
    51: 'Backspace',
    53: 'Escape',
    123: 'ArrowLeft',
    124: 'ArrowRight',
    125: 'ArrowDown',
    126: 'ArrowUp',
    // Navigation Keys
    115: 'Home',
    119: 'End',
    116: 'PageUp',
    121: 'PageDown',
    50: '`',
    27: '-',
    24: '=',
    33: '[',
    30: ']',
    42: '\\',
    41: ';',
    39: "'",
    43: ',',
    47: '.',
    44: '/',
    // Modifiers
    56: 'LeftShift',
    60: 'RightShift',
    59: 'LeftCtrl',
    62: 'RightCtrl',
    58: 'LeftOption',
    61: 'RightOption',
    55: 'LeftCmd',
    54: 'RightCmd',
    63: 'Fn',
    // Function Keys (F1-F12)
    122: 'F1',
    120: 'F2',
    99: 'F3',
    118: 'F4',
    96: 'F5',
    97: 'F6',
    98: 'F7',
    100: 'F8',
    101: 'F9',
    109: 'F10',
    103: 'F11',
    111: 'F12',
  };

  // Core Windows virtual-key map.
  private static winKeyMap: Record<number, string> = {
    8: 'Backspace',
    9: 'Tab',
    13: 'Enter',
    27: 'Escape',
    32: 'Space',
    37: 'ArrowLeft',
    38: 'ArrowUp',
    39: 'ArrowRight',
    40: 'ArrowDown',
    // Navigation Keys
    33: 'PageUp',
    34: 'PageDown',
    35: 'End',
    36: 'Home',
    186: ';',
    187: '=',
    188: ',',
    189: '-',
    190: '.',
    191: '/',
    192: '`',
    219: '[',
    220: '\\',
    221: ']',
    222: "'",
    // Modifiers (Virtual Keys)
    160: 'LeftShift',
    161: 'RightShift',
    162: 'LeftCtrl',
    163: 'RightCtrl',
    164: 'LeftAlt',
    165: 'RightAlt',
    91: 'LeftWindows',
    92: 'RightWindows',
    // Function Keys (VK_F1 - VK_F12: 0x70 - 0x7B)
    112: 'F1',
    113: 'F2',
    114: 'F3',
    115: 'F4',
    116: 'F5',
    117: 'F6',
    118: 'F7',
    119: 'F8',
    120: 'F9',
    121: 'F10',
    122: 'F11',
    123: 'F12',
  };

  // Platform-friendly display symbols.
  private static symbolMap: Record<string, string> = {
    // Mac Symbols
    LeftCmd: 'Left Cmd',
    RightCmd: 'Right Cmd',
    LeftOption: 'Left Option',
    RightOption: 'Right Option',
    LeftCtrl: 'Left Ctrl',
    RightCtrl: 'Right Ctrl',
    LeftShift: 'Left Shift',
    RightShift: 'Right Shift',
    Fn: 'Fn',

    // Windows Symbols (Use text or icons? Mac symbols are standard in web apps often, but let's stick to symbols requested)
    LeftWindows: 'Left Win',
    RightWindows: 'Right Win',
    LeftAlt: 'Left Alt',
    RightAlt: 'Right Alt', // Windows users prefer "Alt" text usually, but symbols requested.

    // Common
    ArrowUp: 'ArrowUp',
    ArrowDown: 'ArrowDown',
    ArrowLeft: 'ArrowLeft',
    ArrowRight: 'ArrowRight',
    Enter: 'Enter',
    Backspace: 'Backspace',
    Escape: 'Escape',
    Tab: 'Tab',
    Space: 'Space',
    // Navigation Keys
    PageUp: 'PageUp',
    PageDown: 'PageDown',
    Home: 'Home',
    End: 'End',
  };

  /**
   * Return the display symbol for a normalized key, or the key name when no symbol exists.
   */
  static getDisplaySymbol(key: string): string {
    return this.symbolMap[key] || key;
  }

  /**
   * Map a native keycode to a normalized key name.
   */
  static mapRawToName(rawCode: number, isMac: boolean): string | null {
    if (isMac) {
      return this.macKeyMap[rawCode] || null;
    } else {
      // A-Z
      if (rawCode >= 65 && rawCode <= 90) {
        return String.fromCharCode(rawCode);
      }
      // 0-9
      if (rawCode >= 48 && rawCode <= 57) {
        return String.fromCharCode(rawCode);
      }
      // F1-F12
      if (rawCode >= 112 && rawCode <= 123) {
        return 'F' + (rawCode - 111);
      }
      return this.winKeyMap[rawCode] || null;
    }
  }

  /**
   * Map KeyboardEvent.code to a space-free CamelCase key name.
   */
  static mapCodeToName(code: string, isMac: boolean): string {
    // Modifier keys.
    if (code === 'AltLeft') return isMac ? 'LeftOption' : 'LeftAlt';
    if (code === 'AltRight') return isMac ? 'RightOption' : 'RightAlt';
    if (code === 'MetaLeft') return isMac ? 'LeftCmd' : 'LeftWindows';
    if (code === 'MetaRight') return isMac ? 'RightCmd' : 'RightWindows';
    if (code === 'ControlLeft') return 'LeftCtrl';
    if (code === 'ControlRight') return 'RightCtrl';
    if (code === 'ShiftLeft') return 'LeftShift';
    if (code === 'ShiftRight') return 'RightShift';

    // Special keys.
    if (code === 'Space') return 'Space';
    if (code === 'Enter') return 'Enter';
    if (code === 'Tab') return 'Tab';
    if (code === 'Escape') return 'Escape'; // Standardize to Escape
    if (code === 'Backspace') return 'Backspace';
    if (code === 'Backquote') return '`';
    if (code === 'Backslash') return '\\';
    if (code === 'Comma') return ',';
    if (code === 'Period') return '.';
    if (code === 'Slash') return '/';
    if (code === 'Semicolon') return ';';
    if (code === 'Quote') return "'";
    if (code === 'BracketLeft') return '[';
    if (code === 'BracketRight') return ']';
    if (code === 'Minus') return '-';
    if (code === 'Equal') return '=';

    // Letter keys.
    if (code.startsWith('Key')) return code.replace('Key', '');

    // Number keys.
    if (code.startsWith('Digit')) return code.replace('Digit', '');
    if (code.startsWith('Numpad')) return code.replace('Numpad', '');

    // Function keys.
    if (code.startsWith('F') && /^F\d+$/.test(code)) return code;

    // Arrow keys already use the normalized form.
    if (code.startsWith('Arrow')) return code;

    // Navigation keys.
    if (code === 'PageUp') return 'PageUp';
    if (code === 'PageDown') return 'PageDown';
    if (code === 'Home') return 'Home';
    if (code === 'End') return 'End';

    return code;
  }

  static handleKeyDown(
    event: KeyboardEvent,
    physicallyHeld: Set<string>,
    editingKeys: Set<string>,
    isMac: boolean,
    maxKeys: number = 3
  ): void {
    event.preventDefault();
    if (event.repeat) return;

    const keyName = this.mapCodeToName(event.code, isMac);

    if (physicallyHeld.size === 0) {
      editingKeys.clear();
    }

    physicallyHeld.add(keyName);
    editingKeys.add(keyName);

    if (editingKeys.size > maxKeys) {
      const arr = Array.from(editingKeys);
      editingKeys.clear();
      arr.slice(0, maxKeys).forEach(key => editingKeys.add(key));
    }
  }

  static handleKeyUp(event: KeyboardEvent, physicallyHeld: Set<string>, isMac: boolean): void {
    event.preventDefault();
    const keyName = this.mapCodeToName(event.code, isMac);
    physicallyHeld.delete(keyName);
  }

  /**
   * Validate a shortcut: it must contain one to three keys and include a modifier or arrow key.
   */
  static isValidShortcut(keys: string[]): boolean {
    if (keys.length === 0 || keys.length > 3) return false;

    const modifiers = [
      'LeftOption',
      'RightOption',
      'LeftAlt',
      'RightAlt',
      'LeftCmd',
      'RightCmd',
      'LeftWindows',
      'RightWindows',
      'LeftCtrl',
      'RightCtrl',
      'LeftShift',
      'RightShift',
      'Fn',
      'ArrowUp',
      'ArrowDown',
      'ArrowLeft',
      'ArrowRight',
      'F1',
      'F2',
      'F3',
      'F4',
      'F5',
      'F6',
      'F7',
      'F8',
      'F9',
      'F10',
      'F11',
      'F12',
      'PageUp',
      'PageDown',
      'Home',
      'End',
    ];

    return keys.some(k => modifiers.includes(k));
  }

  static setToArray(keysSet: Set<string>): string[] {
    return Array.from(keysSet);
  }
}
