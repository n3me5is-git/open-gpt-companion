//! Windows Tasks are shell links to this executable. Never pass user data.
use windows::{
    core::{Interface, Result, HSTRING},
    Win32::{
        Foundation::PROPERTYKEY,
        System::Com::{
            CoCreateInstance, CoInitializeEx, CoUninitialize, StructuredStorage::PROPVARIANT,
            CLSCTX_INPROC_SERVER, COINIT_APARTMENTTHREADED,
        },
        UI::Shell::{
            Common::{IObjectArray, IObjectCollection},
            DestinationList, EnumerableObjectCollection, ICustomDestinationList, IShellLinkW,
            PropertiesSystem::IPropertyStore,
            ShellLink,
        },
    },
};

const TITLE: PROPERTYKEY = PROPERTYKEY {
    fmtid: windows::core::GUID::from_u128(0xf29f85e0_4ff9_1068_ab91_08002b27b3d9),
    pid: 2,
};

pub(super) fn publish(id: String, lang:usize,second:bool) {
    std::thread::spawn(move || {
        let Ok(path) = std::env::current_exe() else {
            return;
        };
        // Dedicated STA. All interfaces drop before the apartment is released.
        let result = unsafe {
            if let Err(e) = CoInitializeEx(None, COINIT_APARTMENTTHREADED).ok() {
                eprintln!("Jump List COM: {e}");
                return;
            }
            let result = commit(&HSTRING::from(path.as_os_str()), &HSTRING::from(id), lang, second);
            CoUninitialize();
            result
        };
        if let Err(e) = result {
            eprintln!("Jump List: {e}");
        }
    });
}

fn commit(path: &HSTRING, id: &HSTRING, lang:usize,second:bool) -> Result<()> {
    unsafe {
        let list: ICustomDestinationList =
            CoCreateInstance(&DestinationList, None, CLSCTX_INPROC_SERVER)?;
        list.SetAppID(id)?;
        let mut slots = 0;
        let _: IObjectArray = list.BeginList(&mut slots)?;
        let result = (|| -> Result<()> {
            let tasks: IObjectCollection =
                CoCreateInstance(&EnumerableObjectCollection, None, CLSCTX_INPROC_SERVER)?;
            for (action, en, italian) in super::TASKS {
                if action=="second" && !second{continue}
                let link: IShellLinkW = CoCreateInstance(&ShellLink, None, CLSCTX_INPROC_SERVER)?;
                link.SetPath(path)?;
                link.SetIconLocation(path, 0)?;
                link.SetArguments(&HSTRING::from(format!("--ogc-{action}")))?;
                let props: IPropertyStore = link.cast()?;
                props.SetValue(&TITLE, &PROPVARIANT::from(crate::i18n::tr(lang,en,italian)))?;
                props.Commit()?;
                tasks.AddObject(&link)?;
            }
            let array: IObjectArray = tasks.cast()?;
            list.AddUserTasks(&array)?;
            list.CommitList()
        })();
        if result.is_err() {
            let _ = list.AbortList();
        }
        result
    }
}
