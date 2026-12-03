# Test Windows notifications in wi-notch

Use the local development package on an x64 Windows PC with Developer Mode enabled to test wi-notch with package identity. Launch the registered app through Start.

1. Close wi-notch if it is running.
2. From the repository root, run `powershell.exe -NoProfile -File .\packaging\register-dev.ps1`. It builds wi-notch and registers the development package from `target\notifications-dev`.
3. Open **wi-notch (Development)** from Start. Click the bell, choose **Enable Windows notifications**, and respond to the Windows prompt.
4. Move the pointer away from the notch and trigger a toast in a Windows app. The notch briefly shows a preview, and the bell opens the list.

Use `-StageOnly` to build the package folder without registering it. You can also use the notification center from `cargo run` where Windows supports the unpackaged listener. Check **Settings → Privacy & security → Notifications** to change permission later.

To unregister the development app for your account, close it and run `Get-AppxPackage -Name HexCore99.WiNotch.Dev | Remove-AppxPackage` in PowerShell.

[Windows notification listener](https://learn.microsoft.com/en-us/windows/apps/develop/notifications/app-notifications/notification-listener) · [Development registration](https://learn.microsoft.com/powershell/module/appx/add-appxpackage?view=windows-11)

## Build a signed Windows x64 installer

The public installer is one executable with a signed MSIX inside it. It registers wi-notch for the current Windows user and opens the app. On first use of the notification center, Windows asks the user for permission to read notifications.

1. Build the MSIX with the exact subject of your signing certificate. Use a four-part package version higher than the last public package version and include the release's third-party notices.

   ```powershell
   powershell.exe -NoProfile -File .\packaging\build-installer.ps1 `
     -Publisher '<certificate subject>' -PackageVersion 0.1.0.2 `
     -NoticesDirectory '<path to third-party notices>'
   ```

2. Sign `target\installer\wi-notch-x64.msix` using a Windows-trusted code-signing certificate. [Microsoft's MSIX signing guide](https://learn.microsoft.com/en-us/windows/msix/package/signing-package-overview)
3. Bundle the signed package into the setup executable.

   ```powershell
   powershell.exe -NoProfile -File .\packaging\build-installer.ps1 `
     -SignedPackage .\target\installer\wi-notch-x64.msix
   ```

4. Sign and timestamp `target\installer\wi-notch-setup-x64.exe`. Verify its signature and test installation, launch, and the notification permission prompt on Windows 11 x64 with Developer Mode off before publishing.
