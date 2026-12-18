
// ARA 1515 Debt Negotiation Planner — proposal simulator (std only).
use crate::grafico::chart_svg;
use crate::json::{arr, num, obj, parse, s, Value};

#[derive(Clone)]
struct Debt { name: String, balance: f64, rate: f64, min_payment: f64 }
#[derive(Clone)]
struct Proposal { kind: String, months: u32, discount_pct: f64, principal: f64, monthly: f64, total: f64, saving: f64, affordable: bool }

fn round2(v: f64) -> f64 { (v * 100.0).round() / 100.0 }
fn money(v: f64) -> String { format!("{:.2}", v) }

pub fn analyze(input: &Value) -> Result<Value, String> {
    let budget = input.get("monthly_budget").and_then(|v| v.as_f64()).ok_or("monthly_budget (number) is required")?;
    let discount = input.get("lump_discount_pct").and_then(|v| v.as_f64()).unwrap_or(0.0);
    if budget <= 0.0 { return Err("monthly_budget must be positive".into()); }
    if !(0.0..=95.0).contains(&discount) { return Err("lump_discount_pct must be between 0 and 95".into()); }
    let raw = input.get("debts").and_then(|v| v.as_arr()).ok_or("debts (array) is required")?;
    if raw.is_empty() { return Err("debts must not be empty".into()); }
    let mut debts = Vec::new();
    for d in raw {
        let name = d.get("name").and_then(|v| v.as_str()).ok_or("each debt needs name")?.to_string();
        let balance = d.get("balance").and_then(|v| v.as_f64()).ok_or("each debt needs balance")?;
        let rate = d.get("monthly_rate_pct").and_then(|v| v.as_f64()).unwrap_or(0.0);
        let min_payment = d.get("min_payment").and_then(|v| v.as_f64()).unwrap_or(0.0);
        if balance <= 0.0 || rate < 0.0 || rate > 50.0 || min_payment < 0.0 {
            return Err(format!("debt '{}' has invalid balance/rate/min_payment", name));
        }
        debts.push(Debt { name, balance, rate, min_payment });
    }
    let total: f64 = debts.iter().map(|d| d.balance).sum();
    let weighted_rate: f64 = debts.iter().map(|d| d.balance * d.rate).sum::<f64>() / total;
    let min_total: f64 = debts.iter().map(|d| d.min_payment).sum();

    // Lump sum gets the full discount; installments keep part of it and
    // amortize at the balance-weighted average rate.
    let mut proposals = Vec::new();
    let lump_principal = total * (1.0 - discount / 100.0);
    proposals.push(Proposal { kind: "lump_sum".into(), months: 1, discount_pct: discount,
        principal: lump_principal, monthly: lump_principal, total: lump_principal,
        saving: total - lump_principal, affordable: lump_principal <= budget });
    for (months, keep) in [(6u32, 0.7f64), (12, 0.5), (24, 0.3)] {
        let disc = discount * keep;
        let principal = total * (1.0 - disc / 100.0);
        let r = weighted_rate / 100.0;
        let monthly = if r > 0.0 { principal * r / (1.0 - (1.0 + r).powi(-(months as i32))) } else { principal / months as f64 };
        let tot = monthly * months as f64;
        proposals.push(Proposal { kind: format!("installments_{}", months), months, discount_pct: disc,
            principal, monthly, total: tot, saving: total - tot, affordable: monthly <= budget });
    }
    let recommended = proposals.iter().filter(|p| p.affordable)
        .min_by(|a, b| a.total.partial_cmp(&b.total).unwrap())
        .or_else(|| proposals.iter().min_by(|a, b| a.monthly.partial_cmp(&b.monthly).unwrap()))
        .unwrap().clone();
    let best_saving = proposals.iter().map(|p| p.saving).fold(f64::MIN, f64::max);

    let mut avalanche = debts.clone();
    avalanche.sort_by(|a, b| b.rate.partial_cmp(&a.rate).unwrap().then(b.balance.partial_cmp(&a.balance).unwrap()));

    let rows: Vec<Value> = proposals.iter().map(|p| obj(vec![
        ("title", s(&p.kind)),
        ("detail", s(&format!("{} month(s) · discount {:.1}% · principal {} · {}/mo · {}",
            p.months, p.discount_pct, money(p.principal), money(p.monthly),
            if p.affordable { "within budget" } else { "over budget" }))),
        ("value", s(&money(p.total))),
    ])).collect();

    Ok(obj(vec![
        ("agent", s("ara1515")), ("reference_date", s("2026-12-18")),
        ("headline", s(&money(recommended.total))),
        ("total_debt", num(total)), ("weighted_rate_pct", num(weighted_rate)),
        ("monthly_budget", num(budget)), ("min_payments_total", num(min_total)),
        ("best_saving", num(best_saving)),
        ("recommended", s(&recommended.kind)),
        ("stats", arr(vec![
            obj(vec![("key", s("stat1")), ("value", s(&money(total)))]),
            obj(vec![("key", s("stat2")), ("value", s(&format!("{:.2}%", weighted_rate)))]),
            obj(vec![("key", s("stat3")), ("value", s(&money(budget)))]),
            obj(vec![("key", s("stat4")), ("value", s(&money(best_saving)))]),
        ])),
        ("rows", arr(rows)),
        ("proposals", arr(proposals.iter().map(|p| obj(vec![
            ("kind", s(&p.kind)), ("months", num(p.months as f64)),
            ("discount_pct", num(p.discount_pct)), ("principal", num(p.principal)),
            ("monthly", num(p.monthly)), ("total", num(p.total)),
            ("saving", num(p.saving)), ("affordable", Value::Bool(p.affordable)),
        ])).collect())),
        ("avalanche_order", arr(avalanche.iter().map(|d| obj(vec![
            ("name", s(&d.name)), ("balance", num(d.balance)),
            ("monthly_rate_pct", num(d.rate)),
            ("share_pct", num(d.balance / total * 100.0)),
        ])).collect())),
        ("chart", arr(proposals.iter().map(|p| obj(vec![
            ("label", s(&p.kind)), ("value", num(round2(p.total))),
        ])).collect())),
        ("disclaimer", s("Educational planning only — not financial or legal advice. Confirm any agreement with the creditor in writing.")),
    ]))
}

pub fn demo_input() -> Value {
    parse(r#"{"monthly_budget":900,"lump_discount_pct":40,"debts":[{"name":"Card A","balance":4200,"monthly_rate_pct":8.5,"min_payment":210},{"name":"Store credit","balance":1800,"monthly_rate_pct":3.2,"min_payment":90},{"name":"Loan B","balance":6000,"monthly_rate_pct":1.9,"min_payment":260}]}"#).unwrap()
}
pub fn demo() -> Value { analyze(&demo_input()).unwrap() }
pub fn grafico_svg() -> String {
    let d = demo();
    let items: Vec<(String, f64)> = d.get("chart").and_then(|v| v.as_arr()).unwrap().iter()
        .map(|c| (c.get("label").unwrap().as_str().unwrap().to_string(), c.get("value").unwrap().as_f64().unwrap())).collect();
    chart_svg("ARA 1515 — proposal totals (demo)", "#a3e635", &items)
}
