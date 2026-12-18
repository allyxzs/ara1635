use ara1635::{compute, demo_input, grafico_svg, parse_input, Input, PAGINA};
#[test] fn demo_first_value() {
    let r = compute(demo_input()).unwrap();
    assert!((r.drift_10myr_km - (550.0)).abs() < 0.01, "{}", r.drift_10myr_km);
}
#[test] fn deterministic() {
    let a = compute(demo_input()).unwrap(); let b = compute(demo_input()).unwrap();
    assert_eq!(a.drift_10myr_km, b.drift_10myr_km);
}
#[test] fn invalid_input() {
    assert!(compute(Input { convergence_cm_year: 1015.0, plate_age_mya: 120.0, crust_thickness_km: 35.0, distance_km: 800.0 }).is_err());
}
#[test] fn parse_example() {
    let i = parse_input("{\"convergence_cm_year\": 5.5, \"plate_age_mya\": 120, \"crust_thickness_km\": 35, \"distance_km\": 800}");
    assert_eq!(i.convergence_cm_year, 5.5);
}
#[test] fn grafico_deterministic_and_file() {
    assert_eq!(grafico_svg(), grafico_svg());
    let f = std::fs::read_to_string("assets/grafico.svg").unwrap();
    assert_eq!(f, grafico_svg());
}
#[test] fn trilingual_page() {
    for tok in ["data-lang=\"en\"", "data-lang=\"pt\"", "data-lang=\"es\"", "localStorage", "f_convergence_cm_year", "r_drift_10myr_km"] {
        assert!(PAGINA.contains(tok), "missing {}", tok);
    }
    assert_eq!(PAGINA.matches("\"f_convergence_cm_year\":").count(), 3);
    assert_eq!(PAGINA.matches("\"r_drift_10myr_km\":").count(), 3);
}
#[test] fn readmes_and_assets() {
    for f in ["README.md", "README.pt-BR.md", "README.es.md"] {
        let t = std::fs::read_to_string(f).unwrap();
        for link in ["README.md", "README.pt-BR.md", "README.es.md", "assets/demo.gif"] {
            assert!(t.contains(link), "{} missing {}", f, link);
        }
    }
    for f in ["assets/logo.svg", "assets/print.png", "assets/demo.gif", "assets/grafico.svg"] {
        assert!(std::fs::metadata(f).unwrap().len() > 100, "{}", f);
    }
}
