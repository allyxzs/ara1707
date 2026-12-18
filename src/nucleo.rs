//! Core: power zones from FTP, W/kg, physics climb estimator.
#[derive(Clone, Debug)]
pub struct Profile { pub ftp_w: f64, pub weight_kg: f64, pub climb_distance_km: f64, pub climb_elevation_m: f64, pub climb_power_w: f64 }
#[derive(Clone, Debug)]
pub struct Zone { pub zone: u32, pub name: &'static str, pub pct_low: f64, pub pct_high: f64, pub low_w: f64, pub high_w: f64 }
#[derive(Clone, Debug)]
pub struct Climb { pub grade_pct: f64, pub speed_kmh: f64, pub time_min: f64, pub vam_m_h: f64, pub w_per_kg: f64 }
#[derive(Clone, Debug)]
pub struct Summary { pub ftp_w: f64, pub weight_kg: f64, pub w_per_kg: f64, pub zones: Vec<Zone>, pub climb: Climb }
pub fn demo_profile() -> Profile { Profile { ftp_w: 250.0, weight_kg: 72.0, climb_distance_km: 8.0, climb_elevation_m: 480.0, climb_power_w: 260.0 } }
const ZONES: [(u32,&str,f64,f64);6] = [(1,"recovery",0.0,55.0),(2,"endurance",56.0,75.0),(3,"tempo",76.0,90.0),(4,"threshold",91.0,105.0),(5,"vo2max",106.0,120.0),(6,"anaerobic",121.0,150.0)];
pub fn zones(ftp: f64) -> Vec<Zone> { ZONES.iter().map(|(z,n,lo,hi)| Zone{zone:*z,name:n,pct_low:*lo,pct_high:*hi,low_w:ftp*lo/100.0,high_w:ftp*hi/100.0}).collect() }
/// Solve P*eff = m*g*v*(grade+crr) + 0.5*rho*CdA*v^3 for v (m/s) by bisection.
pub fn climb_speed_ms(power_w: f64, total_mass_kg: f64, grade: f64) -> f64 {
    let (g,crr,rho,cda,eff) = (9.80665,0.005,1.225,0.32,0.97);
    let target = power_w*eff;
    let f = |v:f64| total_mass_kg*g*v*(grade+crr) + 0.5*rho*cda*v*v*v;
    let (mut lo, mut hi) = (0.0f64, 30.0f64);
    for _ in 0..80 { let mid=(lo+hi)/2.0; if f(mid) < target { lo=mid; } else { hi=mid; } }
    (lo+hi)/2.0
}
pub fn analyze(p:&Profile) -> Result<Summary,String> {
    if !(50.0..=600.0).contains(&p.ftp_w) { return Err("ftp_w must be 50..600".into()); }
    if !(30.0..=200.0).contains(&p.weight_kg) { return Err("weight_kg must be 30..200".into()); }
    if !(0.1..=200.0).contains(&p.climb_distance_km) { return Err("climb_distance_km must be 0.1..200".into()); }
    if !(0.0..=5000.0).contains(&p.climb_elevation_m) { return Err("climb_elevation_m must be 0..5000".into()); }
    if !(30.0..=1200.0).contains(&p.climb_power_w) { return Err("climb_power_w must be 30..1200".into()); }
    let grade = p.climb_elevation_m/(p.climb_distance_km*1000.0);
    if grade > 0.35 { return Err("climb grade above 35% is not supported".into()); }
    let v = climb_speed_ms(p.climb_power_w, p.weight_kg+8.0, grade);
    let time_h = p.climb_distance_km/(v*3.6);
    Ok(Summary{ ftp_w:p.ftp_w, weight_kg:p.weight_kg, w_per_kg:p.ftp_w/p.weight_kg, zones:zones(p.ftp_w),
        climb: Climb{ grade_pct:grade*100.0, speed_kmh:v*3.6, time_min:time_h*60.0,
            vam_m_h: if time_h>0.0 { p.climb_elevation_m/time_h } else { 0.0 }, w_per_kg:p.climb_power_w/p.weight_kg } })
}
pub fn summary_json(s:&Summary) -> String {
    let zones: Vec<String> = s.zones.iter().map(|z| format!("{{\"zone\":{},\"name\":\"{}\",\"pct_low\":{:.0},\"pct_high\":{:.0},\"low_w\":{:.1},\"high_w\":{:.1}}}",z.zone,z.name,z.pct_low,z.pct_high,z.low_w,z.high_w)).collect();
    format!("{{\"ftp_w\":{:.1},\"weight_kg\":{:.1},\"w_per_kg\":{:.3},\"zones\":[{}],\"climb\":{{\"grade_pct\":{:.2},\"speed_kmh\":{:.2},\"time_min\":{:.2},\"vam_m_h\":{:.1},\"w_per_kg\":{:.3}}}}}",
        s.ftp_w,s.weight_kg,s.w_per_kg,zones.join(","),s.climb.grade_pct,s.climb.speed_kmh,s.climb.time_min,s.climb.vam_m_h,s.climb.w_per_kg)
}
