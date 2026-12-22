use super::*;

fn api(version: &str, body: &str) -> String {
    format!("package plugin:notes@{version};\n\ninterface api {{\n{body}\n}}\n")
}

fn snapshot(versions: &[(&str, &str)]) -> Snapshot {
    Snapshot {
        interfaces: versions.iter().map(|(v, body)| api(v, body)).collect(),
        events: None,
    }
}

const BEFORE: &str = "record card { name: string, nickname: option<string> }
  enum sort { person, group }
  show: func(card: card, sort: sort) -> string;";

fn report(old: (&str, &str), new: (&str, &str)) -> Result<Report> {
    compare(&snapshot(&[old]), &snapshot(&[new]), "1.0.0")
}

#[test]
fn a_breaking_change_names_the_field_and_the_version_it_needs() -> Result<()> {
    let after = BEFORE
        .replace("name: string, nickname: option<string>", "name: s64")
        .replace("person, group", "person, group, team");

    for (released, next) in [("1.2.0", "2.0.0"), ("0.3.1", "0.4.0"), ("0.0.2", "0.0.3")] {
        let found = report((released, BEFORE), (released, &after))?;
        let problem = &found.problems[0];
        assert_eq!(problem.why, Why::Breaks);
        assert_eq!(problem.proposed.to_string(), next);
        assert_eq!(
            problem.changes,
            [
                "card.name changed from string to s64",
                "the field nickname was removed from card",
                "the case team was added to sort",
            ]
        );
    }
    Ok(())
}

#[test]
fn a_new_function_needs_a_raise_and_a_raised_version_is_enough() -> Result<()> {
    let after = format!("{BEFORE}\n  count: func() -> u32;");

    let same = report(("1.0.0", BEFORE), ("1.0.0", &after))?;
    let raised = report(("1.0.0", BEFORE), ("1.1.0", &after))?;
    let small = report(("0.2.0", BEFORE), ("0.2.0", &after))?;

    assert_eq!(same.problems[0].proposed.to_string(), "1.1.0");
    assert_eq!(small.problems[0].proposed.to_string(), "0.2.1");
    assert_eq!(raised, Report::default());
    Ok(())
}

#[test]
fn a_new_line_is_allowed_and_the_old_one_may_stay_beside_it() -> Result<()> {
    let new = BEFORE.replace("person, group", "person");

    let replaced = report(("1.0.0", BEFORE), ("2.0.0", &new))?;
    let beside = compare(
        &snapshot(&[("1.0.0", BEFORE)]),
        &snapshot(&[("2.0.0", &new), ("1.0.0", BEFORE)]),
        "1.0.0",
    )?;

    assert!(replaced.problems.is_empty());
    assert!(replaced.notes[0].contains("1.0.0 is no longer offered"));
    assert_eq!(beside, Report::default());
    Ok(())
}

#[test]
fn a_version_never_goes_back() -> Result<()> {
    let found = report(("1.2.0", BEFORE), ("1.1.0", BEFORE))?;

    assert_eq!(found.problems[0].why, Why::WentBack);
    Ok(())
}
