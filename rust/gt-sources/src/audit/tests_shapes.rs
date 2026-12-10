//! The original's "keeps matching the shapes it matched before" and threshold cases.

use super::tests::hits;
use super::*;

#[test]
fn important_overuse_threshold_is_more_than_three_per_file() {
    let t = "!important overuse";
    let three = "a{x:1!important}\nb{x:1!important}\nc{x:1!important}";
    assert!(!hits(t, "a{x:1!important}", Some(three)));
    assert!(hits(
        t,
        "a{x:1!important}",
        Some(&format!("{three}\nd{{x:1!important}}"))
    ));
    assert!(!hits(
        t,
        "a{x:1}",
        Some(&format!("{three}\nd{{x:1!important}}"))
    ));
}

#[test]
fn matches_keep_matching_the_shapes_they_matched_before() {
    let sql = "SQL injection via f-string or % formatting";
    assert!(hits(
        sql,
        "cursor.execute(f\"SELECT * FROM t WHERE id = {uid}\")",
        None
    ));
    assert!(hits(
        sql,
        "cursor.execute(\"SELECT * FROM t WHERE id = %s\" % uid)",
        None
    ));
    assert!(hits(
        sql,
        "cursor.execute(\"SELECT * FROM t WHERE id = {}\".format(uid))",
        None
    ));
    assert!(!hits(
        sql,
        "cursor.execute(\"SELECT * FROM t WHERE id = %s\", (uid,))",
        None
    ));
    assert!(!hits(sql, "cursor.execute(f\"SELECT 1\")", None));
    let click = "onClick on non-interactive element \u{2014} WCAG 2.1.1";
    assert!(hits(click, "<div className=\"row\" onClick={open}>", None));
    assert!(hits(
        click,
        "<li key={i} className={i < step ? \"done\" : \"\"} onClick={() => go(i)}>",
        None
    ));
    assert!(hits(
        click,
        "<div className={cn(\"star\", n <= rating && \"on\")} onClick={() => rate(n)}>",
        None
    ));
    let icon = "Icon-only button missing aria-label";
    assert!(hits(
        icon,
        "<button type=\"button\"><svg viewBox=\"0 0 1 1\" />",
        None
    ));
    assert!(hits(
        icon,
        "<button disabled={page <= 1}><svg viewBox=\"0 0 24 24\" /></button>",
        None
    ));
    let alt = "Image missing alt \u{2014} WCAG 1.1.1 failure";
    assert!(hits(alt, "<Image width={4} src=\"/a.png\" />", None));
    assert!(!hits(alt, "<Image src=\"/a.png\" alt=\"\" />", None));
    assert!(hits("Mutable default argument", "def f(a, b=set()):", None));
    assert!(hits(
        "Inline style object on View or Text",
        "<View pointerEvents={a < b ? \"auto\" : \"none\"} style={{ flex: 1 }}>",
        None
    ));
    assert!(hits(
        "Render-blocking <script> without async or defer",
        "<script data-on={a < b} src=\"/a.js\">",
        None
    ));
}

#[test]
fn shell_and_file_patterns_find_the_dynamic_argument() {
    let (run, fork) = (&security_names().cmd_run, &security_names().cmd_fork);
    let cmd = "Command injection \u{2014} shell exec with dynamic input";
    assert!(hits(cmd, &format!("{run}Sync(join(`rm ${{dir}}`));"), None));
    assert!(hits(
        cmd,
        &format!("{run}(a); {fork}(`ls ${{dir}}`);"),
        None
    ));
    assert!(!hits(cmd, &format!("{run}(a); const s = `${{b}}`;"), None));
    let fs = "Path traversal \u{2014} file system access with user input";
    assert!(hits(fs, "readFile(path.join(base, req.params.f))", None));
    assert!(hits(fs, "readFile(a); readFileSync(body.path)", None));
    assert!(!hits(fs, "readFile(a); log(req.url)", None));
    let leak = "Route handler exposes error stack trace";
    assert!(hits(
        leak,
        "res.json({ ok: false, msg: err.message })",
        None
    ));
    assert!(!hits(
        leak,
        "res.json({ ok: false }); log(err.message)",
        None
    ));
}
