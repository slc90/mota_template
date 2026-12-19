//! Read-only event expressions. Calls are literal map queries, never script execution.
use crate::{
    combat,
    model::{Data, State},
};
use serde_json::Value;

pub(crate) fn truth(v: &Value) -> bool {
    match v {
        Value::Null => false,
        Value::Bool(b) => *b,
        Value::Number(n) => n.as_f64() != Some(0.0),
        Value::String(s) => !s.is_empty(),
        Value::Array(_) | Value::Object(_) => true,
    }
}

pub(crate) fn key(s: &State, x: i32, y: i32, name: &str) -> String {
    match name.trim().split_once(':') {
        Some(("flag", k)) => k.to_owned(),
        Some(("switch", k)) => format!("MT{}@{x}@{y}@{k}", s.f),
        Some(("temp", k)) => format!("@temp@{k}"),
        _ => name.trim().to_owned(),
    }
}

fn read(s: &State, d: &Data, x: i32, y: i32, atom: &str) -> Option<Value> {
    Some(match atom {
        "status:x" => s.x.into(),
        "status:y" => s.y.into(),
        "status:direction" => s.dir.as_str().into(),
        "core.status.floorId" => format!("MT{}", s.f).into(),
        "status:hp" => s.hp.into(),
        "status:atk" => s.atk.into(),
        "status:def" => s.def.into(),
        "status:money" => s.money.into(),
        "Math.round(status:atk*0.03)" => ((s.atk as f64 * 0.03).round() as i64).into(),
        "Math.round(status:def*0.03)" => ((s.def as f64 * 0.03).round() as i64).into(),
        "main.__VERSION__" => "2.8.2".into(),
        "core.hasVisitedFloor('MT42')" => s.visited.contains(&42).into(),
        "core.getEnemyInfo('yellowKnight').def" => s.enemy(d, "yellowKnight")["def"].clone(),
        "core.canBattle('yellowKnight')" => combat::damage(s, d, "yellowKnight")
            .is_some_and(|damage| damage < s.hp)
            .into(),
        "core.searchBlock('whiteWall2', 'MT23').length" => (0..13)
            .flat_map(|y| (0..13).map(move |x| (x, y)))
            .filter(|&(x, y)| d.id(s.tile(23, x, y)) == "whiteWall2")
            .count()
            .into(),
        _ if atom.starts_with("core.status.hero.flags.__auto__.") => {
            s.flag("__auto__")[atom.rsplit('.').next()?].clone()
        }
        _ if atom.starts_with("core.getBlock") || atom.starts_with("blockId:") => {
            // The clock puzzle only checks getBlock for null. Hidden tiles count as absent.
            let (kind, loc) = match atom.strip_prefix("blockId:") {
                Some(loc) => ("core.getBlockId", loc),
                None => atom.strip_suffix(')')?.split_once('(')?,
            };
            let (a, b) = loc.split_once(',')?;
            let n = s.tile(s.f, a.trim().parse().ok()?, b.trim().parse().ok()?);
            match kind {
                "core.getBlockId" if n != 0 => d.id(n).into(),
                "core.getBlockCls" if n != 0 => d.class(n).into(),
                "core.getBlock" if n != 0 => n.into(),
                "core.getBlockId" | "core.getBlockCls" | "core.getBlock" => Value::Null,
                _ => return None,
            }
        }
        _ => {
            let (prefix, id) = atom.split_once(':')?;
            if id.is_empty() || !id.chars().all(|c| c.is_alphanumeric() || c == '_') {
                return None;
            }
            match prefix {
                "item" => s.item(id).into(),
                "flag" | "temp" | "switch" => match s.flag(&key(s, x, y, atom)) {
                    Value::Null => 0.into(),
                    v => v.clone(),
                },
                _ => return None,
            }
        }
    })
}

fn integer(v: &Value) -> Option<i64> {
    v.as_i64().or_else(|| v.as_bool().map(i64::from))
}

fn binary(a: Value, op: &str, b: Value) -> Option<Value> {
    Some(match op {
        "&&" => {
            if truth(&a) {
                b
            } else {
                a
            }
        }
        "===" => (a == b).into(),
        "!==" => (a != b).into(),
        // Dialogue flags are written as true and tested against 1 by the notebook.
        "==" => (a == b || integer(&a).zip(integer(&b)).is_some_and(|(x, y)| x == y)).into(),
        ">=" => (integer(&a)? >= integer(&b)?).into(),
        ">" => (integer(&a)? > integer(&b)?).into(),
        "+" => integer(&a)?.checked_add(integer(&b)?)?.into(),
        "-" => integer(&a)?.checked_sub(integer(&b)?)?.into(),
        "*" => integer(&a)?.checked_mul(integer(&b)?)?.into(),
        _ => return None,
    })
}

// Precedence climbing over a bounded input. No member traversal or dynamic calls.
fn parse(
    src: &mut &str,
    min: u8,
    depth: u8,
    lookup: &impl Fn(&str) -> Option<Value>,
) -> Option<Value> {
    if depth > 24 {
        return None;
    }
    *src = src.trim_start();
    let mut left = match src.chars().next()? {
        '(' => {
            *src = &src[1..];
            let v = parse(src, 0, depth + 1, lookup)?;
            *src = src.trim_start().strip_prefix(')')?;
            v
        }
        '!' => {
            *src = &src[1..];
            (!truth(&parse(src, 6, depth + 1, lookup)?)).into()
        }
        quote @ ('\'' | '"') => {
            let (text, rest) = src[1..].split_once(quote)?;
            *src = rest;
            text.into()
        }
        _ => {
            let mut end = src
                .find(|c: char| !(c.is_alphanumeric() || "_:.,".contains(c)))
                .unwrap_or(src.len());
            if end == 0 {
                return None;
            }
            if src[end..].starts_with('(') {
                end += src[end..].find(')')? + 1;
                for suffix in [".length", ".def"] {
                    if src[end..].starts_with(suffix) {
                        end += suffix.len();
                        break;
                    }
                }
            }
            let (word, rest) = src.split_at(end);
            *src = rest;
            match word {
                "true" => true.into(),
                "false" => false.into(),
                "null" => Value::Null,
                _ if word.as_bytes()[0].is_ascii_digit() => word.parse::<i64>().ok()?.into(),
                _ => lookup(word)?,
            }
        }
    };
    const OPS: [(&str, u8); 9] = [
        ("&&", 1),
        ("===", 2),
        ("!==", 2),
        ("==", 2),
        (">=", 3),
        (">", 3),
        ("+", 4),
        ("-", 4),
        ("*", 5),
    ];
    loop {
        *src = src.trim_start();
        let Some((op, prec)) = OPS.into_iter().find(|&(op, _)| src.starts_with(op)) else {
            break;
        };
        if prec < min {
            break;
        }
        *src = &src[op.len()..];
        left = binary(left, op, parse(src, prec + 1, depth + 1, lookup)?)?;
    }
    Some(left)
}

fn evaluate(mut code: &str, lookup: impl Fn(&str) -> Option<Value>) -> Option<Value> {
    if code.len() > 4096 {
        return None;
    }
    let value = parse(&mut code, 0, 0, &lookup)?;
    code.is_empty().then_some(value)
}

pub(crate) fn eval(s: &State, d: &Data, x: i32, y: i32, code: &str) -> Value {
    evaluate(code, |word| read(s, d, x, y, word)).unwrap_or(Value::Null)
}

pub(crate) fn text(s: &State, d: &Data, x: i32, y: i32, mut raw: &str) -> String {
    let mut out = String::with_capacity(raw.len());
    while let Some((before, tail)) = raw.split_once("${") {
        let Some((code, after)) = tail.split_once('}') else {
            break;
        };
        out.push_str(before);
        match eval(s, d, x, y, code) {
            Value::String(v) => out.push_str(&v),
            v => out.push_str(&v.to_string()),
        }
        raw = after;
    }
    out.push_str(raw);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shop_and_notebook() {
        let run = |code: &str| {
            evaluate(code, |word| {
                Some(match word {
                    "flag:times1" => 3.into(),
                    "flag:对话6" => true.into(),
                    "flag:arg4" => 0.into(),
                    _ => return None,
                })
            })
        };
        assert_eq!(run("20+10*(flag:times1+1)*flag:times1"), Some(140.into()));
        assert_eq!(run("flag:对话6==1 && !flag:arg4 "), Some(true.into()));
        assert_eq!(run("flag:对话6===1"), Some(false.into()));
    }

    #[test]
    fn block_conditions_and_invalid_input() {
        let run = |code: &str| {
            evaluate(code, |word| match word {
                "blockId:5,2" => Some("whiteKing".into()),
                "core.getBlockId(6,2)" => Some(Value::Null),
                _ => None,
            })
        };
        assert_eq!(
            run("(blockId:5,2==='whiteKing') && core.getBlockId(6,2) === null"),
            Some(true.into())
        );
        assert_eq!(run("(1+2"), None);
        assert_eq!(run("1;core.run()"), None);
        assert_eq!(run("9223372036854775807+1"), None);
        assert_eq!(run(&"!".repeat(1000)), None);
    }

    #[test]
    #[ignore = "requires imported 51.zip"]
    fn campaign_expressions() {
        fn scan(v: &Value, field: &str, check: &impl Fn(&str)) {
            match v {
                Value::Object(m) => m.iter().for_each(|(k, v)| scan(v, k, check)),
                Value::Array(a) => a.iter().for_each(|v| scan(v, field, check)),
                Value::String(t) if field != "function" => {
                    if matches!(
                        field,
                        "condition" | "value" | "case" | "loc" | "from" | "to" | "step"
                    ) && t != "default"
                    {
                        check(t);
                    }
                    for part in t.split("${").skip(1) {
                        check(part.split_once('}').unwrap().0);
                    }
                }
                _ => {}
            }
        }
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("assets");
        let d = Data::load(&root).unwrap();
        let mut s = State::new(&d);
        let check = |code: &str| {
            assert!(
                evaluate(code, |word| read(&s, &d, 1, 1, word)).is_some(),
                "{code}"
            );
        };
        for floor in &d.floors {
            scan(floor, "", &check);
        }
        scan(&d.meta["firstData"]["startText"], "", &check);
        for tile in d.maps.as_object().unwrap().values() {
            scan(&tile["event"], "", &check);
            scan(&tile["outEvent"], "", &check);
        }
        for name in ["对话", "商人", "商店", "记事本", "游戏说明", "关于游戏"] {
            scan(&d.common[name], "", &check);
        }
        s.f = 12;
        s.set_flag("MT12@2@3@A", 1);
        s.set_flag("ratio", 3);
        assert!(truth(&eval(&s, &d, 2, 3, "switch:A")));
        assert!(!truth(&eval(&s, &d, 3, 2, "switch:A")));
        assert_eq!(text(&s, &d, 1, 1, "防御+${4*flag:ratio}"), "防御+12");
    }
}
