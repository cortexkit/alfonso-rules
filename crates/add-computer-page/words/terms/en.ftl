# The device on which the page stands, at the start of a sentence.
-add-this-device-first = { $word ->
    [phone] This phone
    [tablet] This tablet
   *[computer] This computer
}
# The same inside a sentence.
-add-this-device = { $word ->
    [phone] this phone
    [tablet] this tablet
   *[computer] this computer
}
# The same before something that belongs to it, as in “this phone’s network”.
-add-this-device-of = { $word ->
    [phone] this phone’s
    [tablet] this tablet’s
   *[computer] this computer’s
}
