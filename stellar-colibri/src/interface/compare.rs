use super::*;

fn differing_length(expected: usize, actual: usize, path: &str, out: &mut Vec<Difference>) {
    if expected != actual {
        out.push(Difference {
            path: format!("{path}.length"),
            expected: Some(json!(expected)),
            actual: Some(json!(actual)),
        })
    }
}
pub(super) fn values(expected: &Value, actual: &Value, path: &str) -> Vec<Difference> {
    if expected == actual {
        return Vec::new();
    }
    let mut out = vec![];
    match (expected, actual) {
        (Value::Array(left), Value::Array(right)) => {
            differing_length(left.len(), right.len(), path, &mut out);
            for (i, (a, b)) in left.iter().zip(right).enumerate() {
                out.extend(values(a, b, &format!("{path}[{i}]")))
            }
        }
        (Value::Object(left), Value::Object(right)) => {
            for key in left
                .keys()
                .chain(right.keys().filter(|k| !left.contains_key(*k)))
            {
                let path = format!("{path}.{key}");
                match (left.get(key), right.get(key)) {
                    (Some(a), Some(b)) => out.extend(values(a, b, &path)),
                    (a, b) => out.push(Difference {
                        path,
                        expected: a.cloned(),
                        actual: b.cloned(),
                    }),
                }
            }
        }
        _ => out.push(Difference {
            path: path.into(),
            expected: Some(expected.clone()),
            actual: Some(actual.clone()),
        }),
    }
    out
}

type Variables = BTreeMap<String, ScSpecTypeDef>;
fn compare_type(
    req: &Requirement,
    actual: &ScSpecTypeDef,
    path: &str,
    bindings: &mut Variables,
) -> Vec<Difference> {
    let expected = match req {
        Requirement::Exact { ty } => ty,
        Requirement::Variable {
            name,
            allowed_types,
        } => {
            if !allowed_types.contains(actual) {
                return vec![Difference {
                    path: path.into(),
                    expected: Some(json!({"variable":name,"allowed_types":allowed_types})),
                    actual: Some(json!(actual)),
                }];
            }
            bindings
                .entry(name.clone())
                .or_insert_with(|| actual.clone())
        }
    };
    if expected == actual {
        Vec::new()
    } else {
        values(&json!(expected), &json!(actual), path)
    }
}

pub(super) fn function(
    expected: &Function,
    actual: &ScSpecFunctionV0,
    bindings: &mut Variables,
) -> Vec<Difference> {
    let mut out = vec![];
    differing_length(
        expected.inputs.len(),
        actual.inputs.len(),
        "inputs",
        &mut out,
    );
    for (i, (a, b)) in expected.inputs.iter().zip(actual.inputs.iter()).enumerate() {
        if a.name.as_bytes() != b.name.as_slice() {
            out.push(Difference {
                path: format!("inputs[{i}].name"),
                expected: Some(json!(a.name)),
                actual: Some(json!(b.name.to_utf8_string_lossy())),
            })
        }
        out.extend(compare_type(
            &a.requirement,
            &b.type_,
            &format!("inputs[{i}].type"),
            bindings,
        ))
    }
    differing_length(
        expected.outputs.len(),
        actual.outputs.len(),
        "outputs",
        &mut out,
    );
    for (i, (a, b)) in expected
        .outputs
        .iter()
        .zip(actual.outputs.iter())
        .enumerate()
    {
        out.extend(compare_type(a, b, &format!("outputs[{i}]"), bindings))
    }
    out
}
