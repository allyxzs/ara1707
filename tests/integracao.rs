use ara1707::grafico::chart_svg;
use ara1707::json::parse_profile;
use ara1707::nucleo::{analyze, climb_speed_ms, demo_profile, summary_json, zones, Profile};
use ara1707::web::PAGE;
fn keys(seg:&str)->Vec<String>{
    // keys are identifiers followed by :"
    let mut out=Vec::new(); let b=seg.as_bytes(); let mut i=0;
    while i<seg.len(){
        if b[i].is_ascii_alphabetic()||b[i]==b'_'{
            let s=i; while i<seg.len()&&(b[i].is_ascii_alphanumeric()||b[i]==b'_'){i+=1;}
            if seg[i..].starts_with(":\""){out.push(seg[s..i].to_string());}
        } else {i+=1;}
    }
    out
}
#[test] fn zones_from_ftp(){let z=zones(250.0);assert_eq!(z.len(),6);assert!((z[1].low_w-140.0).abs()<0.01);assert!((z[3].high_w-262.5).abs()<0.01);}
#[test] fn demo_wkg_and_climb(){let s=analyze(&demo_profile()).unwrap();assert!((s.w_per_kg-3.472).abs()<0.01);assert!(s.climb.speed_kmh>10.0&&s.climb.speed_kmh<25.0);assert!(s.climb.time_min>15.0&&s.climb.time_min<60.0);assert!(s.climb.vam_m_h>500.0);}
#[test] fn more_power_is_faster(){assert!(climb_speed_ms(300.0,80.0,0.06)>climb_speed_ms(200.0,80.0,0.06));}
#[test] fn flat_is_faster_than_steep(){assert!(climb_speed_ms(250.0,80.0,0.0)>climb_speed_ms(250.0,80.0,0.08));}
#[test] fn validation_rejects_bad(){let mut p=demo_profile();p.ftp_w=10.0;assert!(analyze(&p).is_err());let mut q=demo_profile();q.climb_elevation_m=4000.0;assert!(analyze(&q).is_err());}
#[test] fn json_parse_and_summary(){let p=parse_profile("{\"ftp_w\":200,\"weight_kg\":60,\"climb_distance_km\":5,\"climb_elevation_m\":300,\"climb_power_w\":210}").unwrap();let s=analyze(&p).unwrap();let j=summary_json(&s);assert!(j.contains("\"zones\""));assert!(j.contains("\"vam_m_h\""));}
#[test] fn chart_is_deterministic(){assert_eq!(chart_svg(&demo_profile()),chart_svg(&demo_profile()));assert!(chart_svg(&demo_profile()).contains("#f87171"));}
#[test] fn page_trilingual_keys_equal(){
    for l in ["data-lang=\"en\"","data-lang=\"pt\"","data-lang=\"es\"","ara1707-lang","localStorage"]{assert!(PAGE.contains(l),"missing {}",l);}
    let en=PAGE.split("en:{").nth(1).unwrap().split("},\npt:{").next().unwrap();
    let pt=PAGE.split("pt:{").nth(1).unwrap().split("},\nes:{").next().unwrap();
    let es=PAGE.split("es:{").nth(1).unwrap().split("}};").next().unwrap();
    assert_eq!(keys(en),keys(pt));assert_eq!(keys(en),keys(es));assert!(keys(en).len()>=20);
    assert!(PAGE.contains("Cycling Power Lab")&&PAGE.contains("Laboratório de Potência")&&PAGE.contains("Laboratorio de Potencia"));
}
#[test] fn readmes_exist_and_link(){
    let dir=env!("CARGO_MANIFEST_DIR");
    for f in ["README.md","README.pt-BR.md","README.es.md"]{
        let c=std::fs::read_to_string(format!("{}/{}",dir,f)).unwrap();
        assert!(c.contains("README.pt-BR.md")&&c.contains("README.es.md")&&c.contains("assets/demo.gif"),"{}",f);
    }
}
#[test] fn profile_struct_roundtrip(){let p=Profile{ftp_w:300.0,weight_kg:75.0,climb_distance_km:10.0,climb_elevation_m:600.0,climb_power_w:310.0};let s=analyze(&p).unwrap();assert!((s.w_per_kg-4.0).abs()<1e-9);}
