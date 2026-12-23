# R8 rules for the release build.
#
# The UniFFI bindings declare native methods and are called through JNA's direct mapping,
# both of which are invisible to static analysis. Without these rules a minified release
# build fails at runtime with UnsatisfiedLinkError.

# Generated bindings: keep every class, method and native declaration.
-keep class org.muslimtechnician.muajjin.core.** { *; }

# Any class declaring native methods keeps their names, which is how JNA binds them.
-keepclasseswithmembernames,includedescriptorclasses class * {
    native <methods>;
}

# JNA itself is reflective.
-keep class com.sun.jna.** { *; }
-dontwarn com.sun.jna.**

# JNA references desktop-only classes that do not exist on Android.
-dontwarn java.awt.**
-dontwarn javax.swing.**
