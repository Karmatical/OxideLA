<p align="center">
  <img src="assets/oxide-logo.png" alt="Oxide" width="420">
</p>

##
**OxideLA** is a fork of the Oxide Client for Beta 1.7.3 aiming at older legacy android devices (specially android 4) 

> [!NOTE]
> OxideLA as of its currently state is very unstable, and has only been tested on a Android 4 device so far.

## Development (Linux)

### For testing in a physical device

Setup:
1. Clone this repository in your IDE
2. Install **Android Debug Bridge (ADB)**
3. Connect your mobile device through a **USB Port** in your computer
4. Enable **Developer Mode** in your mobile device configuration
5. Then, enable **USB Debugging**
6. Start the **ADB** Server by running `adb start-server`
7. Check if your device is infact connected using `adb devices`. This should output a list of connected devices.
8. Generate a debug keystore
   ```bash
   keytool -genkey -v -keystore debug.keystore -storepass android -alias androiddebugkey -keypass android -keyalg RSA -keysize 2048 -validity 10000 -dname "CN=Android Debug,O=Android,C=US"
   ```

Now for every build and test:
1. Build the project
2. Open terminal in the directory `(PROJECT ROOT)/target/android/`
3. Inside this folder, check for the existence of `oxide-client.apk`, shouldn't this be case, redo the build
4. Run this sequence of commands to produce a valid apk (or else ADB will fail at the install process due to invalid certificates):
  ```bash
     # Update the build-tools version to match your local Android SDK installation
     TOOLS_DIR="\({ANDROID_HOME:-\)HOME/Android/Sdk}/build-tools/36.0.0"
  
     "\$TOOLS_DIR/zipalign" -p -f -v 4 oxide-client.apk oxide-client-aligned.apk && \
     "\$TOOLS_DIR/apksigner" sign --ks debug.keystore --ks-pass pass:android --out oxide-client-signed.apk oxide-client-aligned.apk && \
     adb install -r oxide-client-signed.apk
  ```
5. If everything works, it will perform a sucessful verification, push and your device will have a new application installed.

## Credits

Oxide Client is not affiliated with Mojang or Microsoft. In-game credits for
contributors, Rei's Minimap, Minecraft and its music are under
**Options > Oxide Settings > Credits**.

> [!NOTE]
> Development is AI-assisted, but the final product is reviewed and tested by experienced human programmers.

