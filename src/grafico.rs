//! Deterministic chart SVG: zone staircase over the climb hill.
use crate::nucleo::{analyze, Profile};
pub fn chart_svg(p:&Profile)->String{
    let s=analyze(p).expect("demo profile");
    let mut bars=String::new();
    for (i,z) in s.zones.iter().enumerate(){
        let x=70+i*105; let h=(z.high_w/375.0*300.0).min(320.0); let y=430.0-h;
        bars.push_str(&format!("<rect x=\"{}\" y=\"{:.1}\" width=\"78\" height=\"{:.1}\" rx=\"12\" fill=\"#f87171\" opacity=\"{:.2}\"/><text x=\"{}\" y=\"458\" fill=\"#fecaca\" font-size=\"17\" font-family=\"sans-serif\">Z{} {:.0}W</text>",x,y,h,0.45+0.09*i as f64,x+4,z.zone,z.high_w));
    }
    format!("<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 760 500\"><rect width=\"760\" height=\"500\" rx=\"28\" fill=\"#160a0a\"/><path d=\"M30 430 C220 430 300 130 520 110 L730 95 L730 430 Z\" fill=\"#f87171\" opacity=\"0.16\"/><path d=\"M30 430 C220 430 300 130 520 110 L730 95\" fill=\"none\" stroke=\"#f87171\" stroke-width=\"6\" stroke-linecap=\"round\"/><text x=\"40\" y=\"58\" fill=\"#fff1f2\" font-size=\"30\" font-weight=\"700\" font-family=\"sans-serif\">ARA 1707 · Cycling Power Lab</text><text x=\"40\" y=\"90\" fill=\"#fca5a5\" font-size=\"18\" font-family=\"sans-serif\">FTP {:.0} W · {:.2} W/kg · climb {:.1} min · VAM {:.0} m/h</text>{}</svg>\n",s.ftp_w,s.w_per_kg,s.climb.time_min,s.climb.vam_m_h,bars)
}
