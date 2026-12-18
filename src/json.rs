//! Minimal JSON field extraction (no external crates).
use crate::nucleo::Profile;
fn field_num(obj:&str,key:&str)->Option<f64>{
    let pat=format!("\"{}\"",key); let i=obj.find(&pat)?+pat.len();
    let rest=obj[i..].trim_start().strip_prefix(':')?.trim_start();
    let mut end=0; for (j,c) in rest.char_indices(){ if c.is_ascii_digit()||c=='.'||c=='-' {end=j+c.len_utf8();} else {break;} }
    rest[..end].parse().ok()
}
pub fn parse_profile(input:&str)->Result<Profile,String>{
    Ok(Profile{
        ftp_w:field_num(input,"ftp_w").ok_or("missing ftp_w")?,
        weight_kg:field_num(input,"weight_kg").ok_or("missing weight_kg")?,
        climb_distance_km:field_num(input,"climb_distance_km").ok_or("missing climb_distance_km")?,
        climb_elevation_m:field_num(input,"climb_elevation_m").ok_or("missing climb_elevation_m")?,
        climb_power_w:field_num(input,"climb_power_w").ok_or("missing climb_power_w")?,
    })
}
