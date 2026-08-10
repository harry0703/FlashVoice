; Tauri's default NSIS template enables custom header images but leaves them
; aligned to the left. FlashVoice places its brand mark in the bitmap's
; right-side safe area, so align the header image to the right on installer
; and uninstaller inner pages without maintaining a custom installer template.
!define MUI_HEADERIMAGE_RIGHT
