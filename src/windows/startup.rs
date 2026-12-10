use std::{env, io, os::windows::ffi::OsStrExt};

use windows::{
    ApplicationModel::{StartupTask, StartupTaskState},
    Win32::{
        Foundation::{APPMODEL_ERROR_NO_PACKAGE, ERROR_FILE_NOT_FOUND},
        Storage::Packaging::Appx::GetCurrentPackageFullName,
        System::Registry::{HKEY_CURRENT_USER, REG_SZ, RegDeleteKeyValueW, RegSetKeyValueW},
    },
    core::{HSTRING, w},
};

const STARTUP_TASK_ID: &str = "WiNotchStartup";

pub fn is_packaged() -> bool {
    let mut length = 0;
    unsafe { GetCurrentPackageFullName(&mut length, None) != APPMODEL_ERROR_NO_PACKAGE }
}

pub async fn packaged_state() -> windows::core::Result<StartupTaskState> {
    StartupTask::GetAsync(&HSTRING::from(STARTUP_TASK_ID))?
        .await?
        .State()
}

pub async fn set_packaged_enabled(enabled: bool) -> windows::core::Result<StartupTaskState> {
    let task = StartupTask::GetAsync(&HSTRING::from(STARTUP_TASK_ID))?.await?;
    if enabled {
        task.RequestEnableAsync()?.await
    } else {
        task.Disable()?;
        task.State()
    }
}

pub fn set_portable_enabled(enabled: bool) -> io::Result<()> {
    let key = w!(r"Software\Microsoft\Windows\CurrentVersion\Run");
    let name = w!("wi-notch");
    if !enabled {
        let result = unsafe { RegDeleteKeyValueW(HKEY_CURRENT_USER, key, name) };
        return if result == ERROR_FILE_NOT_FOUND {
            Ok(())
        } else {
            result.ok().map_err(io::Error::other)
        };
    }

    let executable = env::current_exe()?;
    let command: Vec<u16> = [u16::from(b'"')]
        .into_iter()
        .chain(executable.as_os_str().encode_wide())
        .chain([u16::from(b'"'), 0])
        .collect();
    unsafe {
        RegSetKeyValueW(
            HKEY_CURRENT_USER,
            key,
            name,
            REG_SZ.0,
            Some(command.as_ptr().cast()),
            size_of_val(command.as_slice()) as u32,
        )
    }
    .ok()
    .map_err(io::Error::other)
}
