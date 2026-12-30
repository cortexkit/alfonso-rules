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
