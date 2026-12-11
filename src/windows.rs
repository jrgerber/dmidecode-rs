use crate::Opt;
use smbioslib::*;
use std::fmt::Write;
use std::io::Error;

mod dmiopt;

pub fn table_load(_opt: &Opt) -> Result<(SMBiosData, String), Error> {
    let mut output = String::new();

    writeln!(
        &mut output,
        "Getting SMBIOS data from GetSystemFirmwareTable()."
    )
    .unwrap();

    let win_data = load_windows_smbios_data()?;

    writeln!(
        &mut output,
        "SMBIOS {}.{}.{} present.",
        win_data.smbios_major_version(),
        win_data.smbios_minor_version(),
        win_data.dmi_revision()
    )
    .unwrap();

    writeln!(
        &mut output,
        "{} bytes of table data.",
        win_data.table_data_length()
    )
    .unwrap();

    Ok((win_data.smbios_data, output))
}
