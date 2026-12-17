# Im Projektordner mit "source scripts/android-env.sh" laden.
export JAVA_HOME="$HOME/.local/share/stundenbuch/jdk-21"
export ANDROID_HOME="$HOME/Android/Sdk"
export ANDROID_SDK_ROOT="$ANDROID_HOME"
export NDK_HOME="$ANDROID_HOME/ndk/27.3.13750724"
export ANDROID_NDK_HOME="$NDK_HOME"
export ANDROID_AVD_HOME="$HOME/.config/.android/avd"
export PATH="$JAVA_HOME/bin:$ANDROID_HOME/cmdline-tools/19.0/bin:$ANDROID_HOME/platform-tools:$ANDROID_HOME/emulator:$PATH"
