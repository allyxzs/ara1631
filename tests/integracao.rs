use ara1631::grafico::chart_svg;
use ara1631::nucleo::{analyze, class_index, demo, DEMO_JSON};
use ara1631::web::{handle, PAGE_HTML};

#[test]
fn demo_summary() {
    let res = demo();
    assert_eq!(res.summary.count, 5);
    assert!((res.summary.average - 78.58).abs() < 0.01, "{}", res.summary.average);
    assert_eq!(res.summary.top, "Tap sample");
    assert_eq!(res.summary.lowest, "Pond");
}

#[test]
fn class_thresholds() {
    assert_eq!(class_index(80.0), 0);
    assert_eq!(class_index(60.0), 1);
    assert_eq!(class_index(60.0 - 1.0), 2);
}

#[test]
fn example_and_invalid() {
    let text = std::fs::read_to_string("exemplo/exemplo.json").unwrap();
    assert_eq!(analyze(&text).unwrap().summary.count, 5);
    assert!(analyze("{\"items\":[]}").is_err());
    assert!(analyze("not json").is_err());
}

#[test]
fn chart_matches_asset() {
    assert_eq!(chart_svg(), chart_svg());
    assert_eq!(std::fs::read_to_string("assets/grafico.svg").unwrap(), chart_svg());
}

#[test]
fn trilingual_page_and_readmes() {
    for needle in ["data-lang=\"en\"", "data-lang=\"pt\"", "data-lang=\"es\"", "localStorage", "I18N_START"] {
        assert!(PAGE_HTML.contains(needle), "{}", needle);
    }
    // each i18n key appears exactly 3 times (en/pt/es dictionaries)
    for key in ["title", "slogan", "demo", "analyze", "disclaimer", "class_high", "f1"] {
        let pat = format!("\"{}\":", key);
        assert_eq!(PAGE_HTML.matches(&pat).count(), 3, "key {}", key);
    }
    for f in ["README.md", "README.pt-BR.md", "README.es.md"] {
        let text = std::fs::read_to_string(f).unwrap();
        for link in ["README.md", "README.pt-BR.md", "README.es.md", "assets/demo.gif"] {
            assert!(text.contains(link), "{} missing {}", f, link);
        }
    }
}

#[test]
fn health_demo_analyze_handlers() {
    let (status, _, body) = handle("GET", "/api/health", "");
    assert_eq!(status, 200);
    assert_eq!(body, "{\"ok\":true,\"agente\":\"ara1631\",\"porta\":16310}");
    let (status, _, _) = handle("POST", "/api/assess", DEMO_JSON);
    assert_eq!(status, 200);
    let (status, _, _) = handle("GET", "/api/demo", "");
    assert_eq!(status, 200);
}
