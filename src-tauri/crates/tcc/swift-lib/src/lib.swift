// https://github.com/insidegui/AudioCap/blob/93881a4/AudioCap/ProcessTap/AudioRecordingPermission.swift

import SwiftRs
import Foundation
import ApplicationServices
import AVFoundation
import Cocoa

private let TCC_PATH = "/System/Library/PrivateFrameworks/TCC.framework/Versions/A/TCC"

private let apiHandle: UnsafeMutableRawPointer? = {
  dlopen(TCC_PATH, RTLD_NOW)
}()

private typealias PreflightFuncType = @convention(c) (CFString, CFDictionary?) -> Int
private typealias RequestFuncType = @convention(c) (CFString, CFDictionary?, @escaping (Bool) -> Void) -> Void
private typealias ResetFuncType = @convention(c) (CFString, CFString?) -> Int

// ============= Audio Capture Permission =============

@_cdecl("_audio_capture_permission_granted")
public func _audio_capture_permission_granted() -> Bool {
  guard let apiHandle,
    let funcSym = dlsym(apiHandle, "TCCAccessPreflight"),
    let preflight = unsafeBitCast(funcSym, to: PreflightFuncType.self) as PreflightFuncType?
  else {
    return false
  }

  return preflight("kTCCServiceAudioCapture" as CFString, nil) == 0
}

@_cdecl("_request_audio_capture_permission")
public func _request_audio_capture_permission() -> Bool {
  if _audio_capture_permission_granted() {
    return true
  }

  guard let apiHandle,
    let funcSym = dlsym(apiHandle, "TCCAccessRequest"),
    let request = unsafeBitCast(funcSym, to: RequestFuncType.self) as RequestFuncType?
  else {
    return false
  }

  // Schedule the private TCC request on the main queue so macOS can present the system-audio prompt while the
  // asynchronous Tauri command polls the resulting permission state.
  DispatchQueue.main.async {
    request("kTCCServiceAudioCapture" as CFString, nil) { _ in }
  }
  return false
}

@_cdecl("_reset_audio_capture_permission")
public func _reset_audio_capture_permission(bundleId: SRString) -> Bool {
  guard let apiHandle,
    let funcSym = dlsym(apiHandle, "TCCAccessReset"),
    let reset = unsafeBitCast(funcSym, to: ResetFuncType.self) as ResetFuncType?
  else {
    return false
  }

  let nsString = NSString(string: String(describing: bundleId))
  return reset("kTCCServiceAudioCapture" as CFString, nsString as CFString) == 0
}

// ============= Microphone Permission =============

@_cdecl("_request_microphone_permission")
public func _request_microphone_permission() -> Bool {
  let status = AVCaptureDevice.authorizationStatus(for: .audio)
  if status == .authorized {
    return true
  }

  if status == .notDetermined {
    // Tauri commands may run off the main thread. Scheduling the request on the main queue lets macOS present the
    // native authorization dialog without blocking the command runtime.
    DispatchQueue.main.async {
      AVCaptureDevice.requestAccess(for: .audio) { _ in }
    }
  }

  return false
}

@_cdecl("_microphone_permission_granted")
public func _microphone_permission_granted() -> Bool {
  return AVCaptureDevice.authorizationStatus(for: .audio) == .authorized
}

@_cdecl("_reset_microphone_permission")
public func _reset_microphone_permission(bundleId: SRString) -> Bool {
  guard let apiHandle,
    let funcSym = dlsym(apiHandle, "TCCAccessReset"),
    let reset = unsafeBitCast(funcSym, to: ResetFuncType.self) as ResetFuncType?
  else {
    return false
  }

  let nsString = NSString(string: String(describing: bundleId))
  return reset("kTCCServiceMicrophone" as CFString, nsString as CFString) == 0
}

// ============= Accessibility Permission =============

@_cdecl("_accessibility_permission_granted")
public func _accessibility_permission_granted() -> Bool {
  return AXIsProcessTrusted()
}

@_cdecl("_request_accessibility_permission")
public func _request_accessibility_permission() -> Bool {
  let options = [kAXTrustedCheckOptionPrompt.takeUnretainedValue() as String: true] as CFDictionary
  return AXIsProcessTrustedWithOptions(options)
}

@_cdecl("_open_accessibility_settings")
public func _open_accessibility_settings() {
  let url = URL(string: "x-apple.systempreferences:com.apple.preference.security?Privacy_Accessibility")!
  NSWorkspace.shared.open(url)
}
