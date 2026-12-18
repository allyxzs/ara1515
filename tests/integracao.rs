
use ara1515::json::{parse, Value};
use ara1515::nucleo::{analyze, demo, grafico_svg};
fn get<'a>(v: &'a Value, k: &str) -> &'a Value { v.get(k).unwrap_or_else(|| panic!("missing {}", k)) }
fn f(v: &Value, k: &str) -> f64 { get(v, k).as_f64().unwrap() }

#[test]
fn demo_totals_and_lump_saving() {
    let d = demo();
    assert_eq!(f(&d, "total_debt"), 12000.0);
    assert_eq!(f(&d, "best_saving"), 4800.0); // 40% lump discount
    let props = get(&d, "proposals").as_arr().unwrap();
    assert_eq!(props.len(), 4);
    assert_eq!(f(&props[0], "total"), 7200.0);
    assert_eq!(get(&props[0], "affordable"), &Value::Bool(false)); // 7200 > 900 budget
}
#[test]
fn installments_cost_more_than_principal_and_shrink_monthly() {
    let d = demo();
    let props = get(&d, "proposals").as_arr().unwrap();
    for p in &props[1..] { assert!(f(p, "total") > f(p, "principal")); }
    assert!(f(&props[1], "monthly") > f(&props[2], "monthly"));
    assert!(f(&props[2], "monthly") > f(&props[3], "monthly"));
}
#[test]
fn recommendation_is_cheapest_affordable() {
    let d = demo();
    let props = get(&d, "proposals").as_arr().unwrap();
    let rec = get(&d, "recommended").as_str().unwrap();
    let rec_p = props.iter().find(|p| get(p, "kind").as_str() == Some(rec)).unwrap();
    assert_eq!(get(rec_p, "affordable"), &Value::Bool(true));
    for p in props { if get(p, "affordable") == &Value::Bool(true) { assert!(f(rec_p, "total") <= f(p, "total") + 0.01); } }
    // With a huge budget the lump sum wins.
    let rich = analyze(&parse(r#"{"monthly_budget":99999,"lump_discount_pct":40,"debts":[{"name":"X","balance":1000,"monthly_rate_pct":5}]}"#).unwrap()).unwrap();
    assert_eq!(get(&rich, "recommended").as_str(), Some("lump_sum"));
}
#[test]
fn avalanche_orders_by_rate_desc() {
    let d = demo();
    let order = get(&d, "avalanche_order").as_arr().unwrap();
    let names: Vec<&str> = order.iter().map(|x| get(x, "name").as_str().unwrap()).collect();
    assert_eq!(names, vec!["Card A", "Store credit", "Loan B"]);
}
#[test]
fn zero_rate_installments_are_principal_over_months() {
    let d = analyze(&parse(r#"{"monthly_budget":100,"lump_discount_pct":0,"debts":[{"name":"X","balance":1200,"monthly_rate_pct":0}]}"#).unwrap()).unwrap();
    let props = get(&d, "proposals").as_arr().unwrap();
    assert_eq!(f(&props[2], "monthly"), 100.0); // 1200/12
    assert_eq!(f(&props[2], "total"), 1200.0);
}
#[test]
fn validation_errors() {
    assert!(analyze(&parse(r#"{"monthly_budget":0,"debts":[{"name":"X","balance":1}]}"#).unwrap()).is_err());
    assert!(analyze(&parse(r#"{"monthly_budget":10,"debts":[]}"#).unwrap()).is_err());
    assert!(analyze(&parse(r#"{"monthly_budget":10,"lump_discount_pct":99,"debts":[{"name":"X","balance":1}]}"#).unwrap()).is_err());
    assert!(analyze(&parse(r#"{"monthly_budget":10,"debts":[{"name":"X","balance":-5}]}"#).unwrap()).is_err());
    assert!(parse("{not json").is_err());
}
#[test]
fn demo_is_deterministic_and_chart_matches() {
    assert_eq!(demo().to_json(), demo().to_json());
    let svg = grafico_svg();
    assert!(svg.contains("lump_sum") && svg.contains("#a3e635"));
    assert_eq!(svg, grafico_svg());
}

fn i18n_keys(page: &str, lang: &str) -> Vec<String> {
    let start = page.find(&format!("{}:{{", lang)).unwrap_or_else(|| panic!("{} dictionary missing", lang));
    let rest = &page[start + lang.len() + 1..];
    let end = rest.find("},\n").unwrap();
    let parsed = ara1515::json::parse(&rest[..=end]).expect("i18n dictionary is valid JSON");
    match parsed { ara1515::json::Value::Obj(m) => m.keys().cloned().collect(), _ => panic!("dictionary not object") }
}
#[test]
fn trilingual_page_and_readmes() {
    let page = ara1515::web::PAGE;
    let en = i18n_keys(page, "en");
    assert!(en.len() >= 15, "en keys: {:?}", en);
    assert_eq!(i18n_keys(page, "pt"), en);
    assert_eq!(i18n_keys(page, "es"), en);
    for l in ["en", "pt", "es"] { assert!(page.contains(&format!("data-lang=\"{}\"", l))); }
    assert!(page.contains("localStorage.getItem(\"ara1515-lang\")||\"en\""));
    assert!(page.contains("<html lang=\"en\">"));
    assert!(!page.contains("https://"), "no external resources/CDN");
    for f in ["README.md", "README.pt-BR.md", "README.es.md"] {
        let text = std::fs::read_to_string(f).unwrap_or_else(|_| panic!("{} missing", f));
        let head = &text[..text.len().min(1400)];
        for other in ["README.md", "README.pt-BR.md", "README.es.md"] {
            if other != f { assert!(head.contains(other), "{} must link {}", f, other); }
        }
        assert!(text.contains("assets/demo.gif"));
        assert!(text.contains("127.0.0.1:15150"));
    }
}

