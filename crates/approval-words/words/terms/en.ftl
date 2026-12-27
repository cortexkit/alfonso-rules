# What we call the device showing the approval when it is mentioned inside a sentence.
-this-device = { $word ->
    [android_phone] this phone
    [iphone] this iPhone
    [ipad] this iPad
   *[computer] this computer
}

# The same device at the start of an English sentence.
-this-device-first = { $word ->
    [android_phone] This phone
    [iphone] This iPhone
    [ipad] This iPad
   *[computer] This computer
}

# The basic lock the device has to have set up, not necessarily enough to approve.
-screen-lock = { $word ->
    [android_phone] a screen lock
    [iphone] a passcode
    [ipad] a passcode
   *[computer] a password
}

# The settings to open to set up the device lock.
-device-settings = { $word ->
    [android_phone] Android’s settings
    [iphone] Settings
    [ipad] Settings
   *[computer] your computer’s settings
}

# The system check that follows the button. The button has its own form when the check is not known in advance.
-check-method = { $word ->
    [fingerprint] your fingerprint
    [face] your face
    [screen_lock] your screen lock
    [face_id] Face ID
    [touch_id] Touch ID
    [windows_hello] Windows Hello
    [password] your password
   *[then_verify] the system check
}

# The app doesn't recognize the id of a CortexKit part. Don't show the id as its name.
-unnamed-service = Unnamed service

# The names of the safety levels, as labels beside the old and new setting.
-safety-level = { $word ->
    [open] Open
    [balanced] Balanced
    [careful] Careful
    [locked] Locked
   *[custom] Custom
}
