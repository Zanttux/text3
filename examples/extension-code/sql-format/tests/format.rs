//! What the layout does, case by case.

use sql_format::{LineEnding, Options, format};

const TWO: Options = Options {
    tab_width: 2,
    line_ending: LineEnding::Lf,
};

/// `input` gives `want`, and `want` stays.
#[track_caller]
fn lays(input: &str, want: &str) {
    assert_eq!(format(input, TWO).as_deref(), Ok(want), "input: {input:?}");
    assert_eq!(format(want, TWO).as_deref(), Ok(want), "a second time");
}

#[track_caller]
fn keeps(text: &str) {
    lays(text, text);
}

#[track_caller]
fn refuses(input: &str, part: &str) {
    let error = format(input, TWO).expect_err(input);
    assert!(error.contains(part), "{input:?}: {error}");
}

#[test]
fn main_clauses_start_lines() {
    lays(
        "select a, b from t where x = 1 and y = 2 group by a, b having n > 1 or n < 0 order by a desc, b limit 5, 10;",
        "select a,\n  b\nfrom t\nwhere x = 1\n  and y = 2\ngroup by a,\n  b\nhaving n > 1\n  or n < 0\norder by a desc,\n  b\nlimit 5, 10;",
    );
}

#[test]
fn letter_case_stays_and_white_space_is_made_one() {
    lays("SeLeCt   A\n\n\t ,B\nFroM\n\n T", "SeLeCt A ,\n  B\nFroM T");
}

#[test]
fn a_space_follows_a_comma_and_no_other_space_is_added() {
    lays(
        "select a,b,f(x,y)from t where a=1",
        "select a,\n  b,\n  f(x, y)\nfrom t\nwhere a=1",
    );
}

#[test]
fn joins_start_lines() {
    lays(
        "select * from a inner join b on a.i = b.i and a.j = b.j left outer join c using (i) cross join d",
        "select *\nfrom a\ninner join b on a.i = b.i\n  and a.j = b.j\nleft outer join c using (i)\ncross join d",
    );
}

#[test]
fn functions_that_are_also_keywords_stay_in_line() {
    lays(
        "select left(a, 1), right (b, 2), replace(c, 'x', 'y'), extract(year from d), trim(both from e) from t",
        "select left(a, 1),\n  right (b, 2),\n  replace(c, 'x', 'y'),\n  extract(year from d),\n  trim(both from e)\nfrom t",
    );
    lays(
        "select a is distinct from b, t.from, sum(x) over (partition by y order by z) from t for update",
        "select a is distinct from b,\n  t.from,\n  sum(x) over (partition by y order by z)\nfrom t for update",
    );
}

#[test]
fn between_keeps_its_and() {
    lays(
        "select 1 from t where a between 1 and 2 and b not between 3 and 4",
        "select 1\nfrom t\nwhere a between 1 and 2\n  and b not between 3 and 4",
    );
}

#[test]
fn subqueries_are_indented() {
    lays(
        "select * from (select id from u where a in (select b from v)) s where exists (select 1)",
        "select *\nfrom (\n  select id\n  from u\n  where a in (\n    select b\n    from v\n  )\n) s\nwhere exists (\n  select 1\n)",
    );
    lays(
        "with a as (select 1), b as (select 2) select * from a union all select * from b",
        "with a as (\n  select 1\n),\nb as (\n  select 2\n)\nselect *\nfrom a\nunion all\nselect *\nfrom b",
    );
    lays(
        "(select 1) union (select 2)",
        "(\n  select 1\n)\nunion (\n  select 2\n)",
    );
}

#[test]
fn case_has_a_line_for_each_branch() {
    lays(
        "select case when a and b then 1 else 2 end as x, y from t",
        "select case\n    when a and b then 1\n    else 2\n  end as x,\n  y\nfrom t",
    );
}

#[test]
fn inserts_updates_and_deletes() {
    lays(
        "insert into t (a, b) values (1, 2), (3, 4) on conflict (a) do update set b = 1 returning *",
        "insert into t (a, b)\nvalues (1, 2),\n  (3, 4)\non conflict (a) do update\nset b = 1\nreturning *",
    );
    lays(
        "update t set a = 1, b = 2 where c",
        "update t\nset a = 1,\n  b = 2\nwhere c",
    );
    lays("delete from t where c", "delete from t\nwhere c");
    lays(
        "insert into t select * from u",
        "insert into t\nselect *\nfrom u",
    );
}

#[test]
fn several_statements() {
    lays(
        "select 1;select 2;\n\n\n\nselect 3 ; ",
        "select 1;\nselect 2;\n\nselect 3 ; ",
    );
}

#[test]
fn what_is_around_the_query_stays() {
    lays("  \n\tselect 1\n", "  \n\tselect 1\n");
    lays("\u{feff}select a from t", "\u{feff}select a\nfrom t");
    keeps("");
    keeps(" \r\n\t ");
    keeps(";;");
}

#[test]
fn other_statements_and_other_text_are_kept_as_they_are() {
    keeps("create table t (\n    a int,   -- id\n    b text\n);\ngrant select, update on t to u;");
    keeps("Dear  reader,\n\n   this is  not a query (at all).\n");
    keeps("DELIMITER $$\ncreate procedure p() begin select 1; end$$\nDELIMITER ;\n");
    keeps("copy t from stdin;\n1\tit's  here\nselect  a from b\n\\.\n");
    lays(
        "create view v as select a from t",
        "create view v as\nselect a\nfrom t",
    );
    lays(
        "explain  analyze select a from t",
        "explain  analyze\nselect a\nfrom t",
    );
}

#[test]
fn quoted_text_keeps_every_byte() {
    for quoted in [
        "'a  from\n\r\n b'",
        "'it''s  select'",
        "E'a\\'  from'",
        "e'\\\\'",
        "'it\\'s  from'",
        "'C:\\'",
        "\"from  where\"",
        "\"a\"\"  b\"",
        "`select  from`",
        "[order  by]",
        "[it's  here]",
        "[a]]  b]",
        "arr['a ]  b']",
        "ARRAY[[1,  2],[3]]",
        "$$ select  ' from $$",
        "$tag$ a $$ b\n  $tag$",
        "q'[it's  ]  here]'",
        "/* a /* nested  */ still  */",
    ] {
        let out = format(&format!("select {quoted} from t"), TWO);
        assert_eq!(out, Ok(format!("select {quoted}\nfrom t")), "{quoted}");
    }
}

#[test]
fn adjacent_strings_keep_their_line() {
    lays("select 'a'\n   'b'", "select 'a'\n'b'");
    lays("select 'a'   'b'", "select 'a' 'b'");
}

#[test]
fn comments_stay_where_they_were() {
    lays(
        "-- top  \nselect a, -- first  select from\n b /* two */ from t\n-- end",
        "-- top  \nselect a, -- first  select from\n  b /* two */\nfrom t\n-- end",
    );
    lays(
        "select a\n /* own\n  line */\nfrom t",
        "select a\n/* own\n  line */\nfrom t",
    );
    lays("select 1--1 from t\nwhere x", "select 1--1 from t\nwhere x");
}

#[test]
fn a_hash_may_start_a_comment() {
    lays(
        "select a # don't  from\nfrom t",
        "select a # don't  from\nfrom t",
    );
    lays("select a from t #from  u", "select a\nfrom t #from  u");
    lays(
        "select d #>> '{a,b}' from t\nwhere x",
        "select d #>> '{a,b}' from t\nwhere x",
    );
    lays(
        "select * from #tmp  where a = 1",
        "select *\nfrom #tmp  where a = 1",
    );
    refuses("select * from #tmp where a = 'x\ny'", "#");
}

#[test]
fn lines_of_client_programs_stay_lines() {
    lays(
        "select a from t\nGO\nselect 2\ngo\n",
        "select a\nfrom t\nGO\nselect 2\ngo\n",
    );
    lays("select 1\n/\n", "select 1\n/\n");
    lays("select 1\n  GO\nselect 2", "select 1\nGO\nselect 2");
    lays("select a, go from t", "select a,\n  go\nfrom t");
    lays(
        "select a from t \\gset  x\nselect 2",
        "select a\nfrom t \\gset  x\nselect 2",
    );
}

#[test]
fn operators_stay_whole_and_apart() {
    lays(
        "select - -1, a<=b, c::text, d->>'k', e@>f, g - > h, 1. from t",
        "select - -1,\n  a<=b,\n  c::text,\n  d->>'k',\n  e@>f,\n  g - > h,\n  1.\nfrom t",
    );
}

#[test]
fn what_is_not_closed_is_refused() {
    refuses("select 'a", "string");
    refuses("select E'a\\'", "string");
    refuses("select \"a", "quoted name");
    refuses("select `a", "quoted name");
    refuses("select [a", "bracket");
    refuses("select $x$ a $y$", "dollar");
    refuses("select 1 /* a", "comment");
    refuses("select q'[a'", "string");
    refuses("select 1,\r\n 2,\r\n 'a", "line 3");
}

#[test]
fn a_text_that_reads_two_ways_is_refused() {
    // With the backslash as an escape the string ends at the third quote,
    // without it at the second.
    refuses("select 'a\\' , ' b  ' -- '", "two ways");
}

#[test]
fn the_context_gives_indent_and_line_ending() {
    let options = Options {
        tab_width: 4,
        line_ending: LineEnding::CrLf,
    };
    assert_eq!(
        format("select a, b\nfrom t", options),
        Ok("select a,\r\n    b\r\nfrom t".to_string())
    );
    let options = Options {
        tab_width: 0,
        line_ending: LineEnding::Cr,
    };
    assert_eq!(
        format("select a, b", options),
        Ok("select a,\r b".to_string())
    );
}

#[test]
fn a_megabyte_of_parentheses() {
    let text = format!("select {}1{}", "(".repeat(1 << 19), ")".repeat(1 << 19));
    assert_eq!(format(&text, TWO), Ok(text.clone()));
}

#[test]
fn a_megabyte_of_subqueries_is_bounded() {
    let text = format!(
        "select {}1{}",
        "(select ".repeat(1 << 17),
        ")".repeat(1 << 17)
    );
    // The indent stops growing, or the result is refused as too large.
    match format(&text, TWO) {
        Ok(out) => assert!(out.len() <= text.len() * 8 + (64 << 10)),
        Err(error) => assert!(error.contains("too large"), "{error}"),
    }
}

#[test]
fn a_megabyte_on_one_line() {
    let text = format!("select {}a from t", "a, ".repeat(1 << 19 >> 1));
    let out = format(&text, TWO).expect("formats");
    assert!(out.ends_with("  a\nfrom t"));
    assert_eq!(format(&out, TWO), Ok(out.clone()));
}

#[test]
fn openers_that_never_close_take_no_square_time() {
    // Each of these would be searched for to the end of the text again.
    for unit in ["[[] ", "/* /* */ ", "[[1]] ", "[a]] "] {
        let text = format!("select {}1", unit.repeat(1 << 17));
        let _ = format(&text, TWO);
    }
}

#[test]
fn a_statement_without_a_semicolon_leaves_the_next_one_alone() {
    lays(
        "select a from t\ncreate table u (\n    b int\n)",
        "select a\nfrom t\ncreate table u (\n    b int\n)",
    );
    lays(
        "select a from t\nupdate u set b = 1",
        "select a\nfrom t\nupdate u\nset b = 1",
    );
}
