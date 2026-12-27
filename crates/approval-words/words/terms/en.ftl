# Value inside status and setup lines, e.g. “Phone access isn’t set up for this phone” or “Sealed on this iPhone”.
# $word: device displaying the approval—Android phone, iPhone, iPad, or computer; never the separate vault computer.
-this-device = { $word ->
    [android_phone] this phone
    [iphone] this iPhone
    [ipad] this iPad
   *[computer] this computer
}

# Same device as subject at the start of a sentence, e.g. “This iPhone can’t approve this”.
# $word: Android phone, iPhone, iPad, or computer, whichever is showing the approval.
-this-device-first = { $word ->
    [android_phone] This phone
    [iphone] This iPhone
    [ipad] This iPad
   *[computer] This computer
}

# Value after “set up” or as the subject of “alone isn’t enough”. A base device lock, not face or fingerprint verification.
# $word: Android phone uses a screen lock, iPhone/iPad a passcode, computer a password.
-screen-lock = { $word ->
    [android_phone] a screen lock
    [iphone] a passcode
    [ipad] a passcode
   *[computer] a password
}

# Value after “in” in the instructions for setting up the lock or biometrics where the person is answering.
# $word: Android phone, iPhone, iPad, or computer; name that device’s settings, not the vault computer’s.
-device-settings = { $word ->
    [android_phone] Android’s settings
    [iphone] Settings
    [ipad] Settings
   *[computer] your computer’s settings
}

# Value after “with” on buttons such as “Allow all 3 with Face ID”. $word: the identity check expected after the tap.
# The then_verify choice has a full separate button form (“… then verify it’s you”); its term is only a fallback.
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

# Name used with the same grammar as a CortexKit part, e.g. “Restarts Unnamed service” or “Unnamed service asks”.
# When the app cannot identify a part, use this rather than an internal identifier or a guessed name.
-unnamed-service = Unnamed service

# Values beside Safety level, e.g. “Balanced → Careful” or just “Careful”. Capitalize as setting labels.
# $word: Open, Balanced, Careful, Locked, or Custom; it can be a previous or proposed level, not proof either is currently active.
-safety-level = { $word ->
    [open] Open
    [balanced] Balanced
    [careful] Careful
    [locked] Locked
   *[custom] Custom
}
