//! What the layout does, case by case.

use sql_format::{LineEnding, MAX_INPUT, Options, format};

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
        "select case\n  when a and b then 1\n  else 2\nend as x,\n  y\nfrom t",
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
fn a_line_that_reads_two_ways_is_kept() {
    // `#` as a comment, an operator or part of a name.
    lays(
        "select a # don't  from\nfrom t",
        "select a # don't  from\nfrom t",
    );
    lays("select a from t #from  u", "select a\nfrom t #from  u");
    lays(
        "select * from #tmp  where a = 1",
        "select *\nfrom #tmp  where a = 1",
    );
    lays(
        "select d #>> '{a,b}' from t\nwhere x  and y",
        "select d #>> '{a,b}' from t\nwhere x\n  and y",
    );
    lays(
        "select a, b\nfrom #tmp  t\nwhere x = 1 and y = 2",
        "select a,\n  b\nfrom #tmp  t\nwhere x = 1\n  and y = 2",
    );
    // A backslash before a quote.
    keeps("select 'a\\' , ' b  ' -- '");
}

#[test]
fn what_is_a_string_in_any_reading_keeps_every_byte() {
    for text in [
        "select serial# from v$session where a = 'one\nfrom,two  words';\n-- don't",
        "select b # 1, 'one\nfrom,two  words' from t; -- it's",
        "select 5--1, 'one\nfrom,two  words'; -- it's",
        "select 1 /* a /* b */, '*/ from,x' as y -- '",
        "select 'a\\' x  y', 'b' #it\\'s",
    ] {
        keeps(text);
    }
}

#[test]
fn readings_that_differ_only_in_where_a_piece_ends() {
    // Inside a comment or a name in every reading, but the line break ends
    // the comment in one of them only.
    keeps("select $a#[\r#]\nb (1\n");
    keeps("select x # don't\n--y( '\n(1)");
}

#[test]
fn after_what_may_begin_a_comment_the_line_breaks_stay() {
    // No reading's comment grows or shrinks, one that does not close the
    // text either: a second run reads the same.
    lays("select a -- b, c from d", "select a -- b, c from d");
    lays("select a, '#', b from t", "select a,\n  '#',\n  b\nfrom t");
    lays("select '//'\n'x'  from t", "select '//'\n'x'\nfrom t");
}

#[test]
fn a_mark_inside_a_string_holds_nothing() {
    lays(
        "select * from t where url like 'http://%' and a = '#--\\' order by id",
        "select *\nfrom t\nwhere url like 'http://%'\n  and a = '#--\\'\norder by id",
    );
}

#[test]
fn the_part_before_a_mark_is_laid_out() {
    lays(
        "select a, b from #tmp where x = 1 and y = 2",
        "select a,\n  b\nfrom #tmp where x = 1 and y = 2",
    );
    lays(
        "select a, b from t where c -- why, and what",
        "select a,\n  b\nfrom t\nwhere c -- why, and what",
    );
}

#[test]
fn a_text_with_nowhere_to_break_is_returned_without_a_message() {
    keeps("delete from #t where a = 1");
    keeps("delete from t\nwhere a #1 and b");
    // Partly laid out by the first run: the second says the same.
    lays(
        "select a, b from #temp where a > 1",
        "select a,\n  b\nfrom #temp where a > 1",
    );
    lays("select serial#, b from t", "select serial#, b from t");
}

#[test]
fn an_open_quote_on_a_line_of_a_client_program_is_refused() {
    for (text, line) in [
        (
            "select 1 \\; select 'one\nfrom,two  words';\n\\echo it's done",
            "Line 1",
        ),
        ("select 1;\n\\echo it's done\nselect 'a  b'; -- '", "Line 2"),
        ("select 1\\G\n\\! echo it's", "Line 2"),
        ("select 1 \\echo it's\nselect 'a  b';\n-- '", "Line 1"),
        (
            "select 'c:\\' as a, 'x  y' as b from dual;\nspool it's",
            "Line 2",
        ),
        ("rem it's\nselect 'a,  b' from t;\nrem it's", "Line 1"),
        ("prompt say \"a\nselect 1", "Line 1"),
        ("! echo `date\nselect 1", "Line 1"),
        (
            "select 1;\r\nset sqlprompt it's\r\nselect 'a  b'; -- '",
            "Line 2",
        ),
        ("go\n:setvar x it's", "Line 2"),
        ("select 1\n@it's", "Line 2"),
    ] {
        refuses(text, line);
    }
    // Also where only the result would have such a line.
    refuses("select \"\ngo\nset\" from t -- \"", "result would leave");
    // Closed on the line, SQL that only begins like a command, COPY data.
    lays(
        "select a from t where b\n!= 'x\ny'",
        "select a\nfrom t\nwhere b != 'x\ny'",
    );
    keeps("select a\nfrom t\n\\echo 'it''s'");
    keeps("update t\nset a = 'one\ntwo'");
    keeps("copy t from stdin;\n1\t\\N\tit's\n\\.\n");
    keeps("select a -- see \\d, it's\nfrom t");
    lays("select 'c:\\', 'd' from t", "select 'c:\\',\n  'd'\nfrom t");
    lays(
        "select a from t where b = 'it\\'s'",
        "select a\nfrom t\nwhere b = 'it\\'s'",
    );
}

#[test]
fn a_hash_comment_is_left_alone() {
    lays(
        "select a from t #x,y\nwhere b",
        "select a\nfrom t #x,y\nwhere b",
    );
}

#[test]
fn a_slash_is_not_left_alone_on_a_line() {
    lays("select  a -- c\n/ from t", "select a -- c\n/ from t");
}

#[test]
fn a_line_that_begins_like_a_command_is_not_joined_or_split() {
    // Even where it is inside a string, or not split off as a statement.
    keeps("select 'a\nexit\n' as b");
    lays(
        "select a from t where\nrem x and y",
        "select a\nfrom t\nwhere\nrem x and y",
    );
}

#[test]
fn nothing_is_put_inside_what_another_reading_takes_for_one_piece() {
    // Flat: a comment and the string 'a*/'. Nested: one comment to `a*/`.
    // Every byte is protected in both, so only the boundary differs.
    keeps("select 1,/* /* */'a*/' -- '");
}

#[test]
fn no_line_is_broken_after_a_mark_that_no_reading_left_closed() {
    // As a comment, `#` leaves the last quote open; a break after a comma
    // would close it again, and a second run would read otherwise.
    lays("select a #b,c, '\n' from t", "select a #b, c, '\n'\nfrom t");
}

#[test]
fn a_line_inside_a_string_ends_no_statement() {
    // The second line begins like a psql command, but is part of a string.
    lays(
        "(select'\n\\'[]'\n'SELECT",
        "(\n  select'\n\\'[]'\n'\n  SELECT",
    );
}

#[test]
fn a_query_after_a_client_line_is_laid_out() {
    lays(":r file\nselect a from t", ":r file\nselect a\nfrom t");
}

#[test]
fn too_many_marks_in_a_long_text_are_refused() {
    // Every mark that dialects read differently, then much text.
    let marks = "select 1 # 2 --3 /* /* */ '\\' x' [a-b] \\g\n$a$ $a$ \n";
    let text = format!("{marks}{}", "a, ".repeat(MAX_INPUT / 4));
    refuses(&text, "dialects");
}

#[test]
fn a_comment_that_opens_another_is_no_trouble() {
    lays(
        "select 1 /* a /* b */ from t",
        "select 1 /* a /* b */\nfrom t",
    );
    let text = format!("select a{} from t", ",b /* see src/* */".repeat(2000));
    let out = format(&text, TWO).expect("formats");
    assert!(out.ends_with("/* see src/* */\nfrom t"));
}

#[test]
fn no_line_begins_like_a_command_of_a_client_program() {
    lays("select a, go from t", "select a, go\nfrom t");
    lays(
        "select a, /* c */ go from t",
        "select a, /* c */ go\nfrom t",
    );
    lays(
        "select a, exit, spool, @b, :c from t",
        "select a, exit, spool, @b, :c\nfrom t",
    );
}

#[test]
fn lines_of_client_programs_keep_their_own_line() {
    for line in [
        "GO",
        "go 5",
        "GO /* end */",
        "go;",
        "  go",
        "/",
        ":setvar x 1",
        ":r file",
        "spool off",
        "@file",
        "!! dir",
        "exit",
        "exec  p",
        "\\echo  hi",
    ] {
        lays(
            &format!("select a from t\n{line}\nselect b from u"),
            &format!("select a\nfrom t\n{line}\nselect b\nfrom u"),
        );
    }
    lays(
        "select a from t\nset nocount on",
        "select a\nfrom t\nset nocount on",
    );
}

#[test]
fn touching_pieces_stay_touching() {
    lays(
        "select a.b,f(x)::int,-1,x!=y,z[1],'a'x from t",
        "select a.b,\n  f(x)::int,\n  -1,\n  x!=y,\n  z[1],\n  'a'x\nfrom t",
    );
}

#[test]
fn no_line_starts_between_touching_pieces() {
    lays("select a where x=?and y=1", "select a\nwhere x=?and y=1");
}

#[test]
fn a_name_after_a_dot_opens_no_clause() {
    lays("select t.where or b from u", "select t.where or b\nfrom u");
}

#[test]
fn the_indent_stops_at_sixteen_levels() {
    let text = format!("select {}1{}", "(select ".repeat(20), ")".repeat(20));
    let out = format(&text, TWO).expect("formats");
    let widest = out
        .lines()
        .map(|line| line.len() - line.trim_start().len())
        .max();
    assert_eq!(widest, Some(32));
}

#[test]
fn a_delimiter_script_is_not_touched() {
    keeps("select a from t;\nDELIMITER $$\n");
}

#[test]
fn explain_and_create_as_are_laid_out_from_the_query() {
    lays(
        "explain (analyze, format text) select a from t",
        "explain (analyze, format text)\nselect a\nfrom t",
    );
    lays("explain update t set a = 1", "explain\nupdate t\nset a = 1");
    lays("select 1; (select 2)", "select 1;\n(\n  select 2\n)");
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

/// Half of the input limit, with room for the rest of the query.
const HALF: usize = MAX_INPUT / 2 - 8;

#[test]
fn over_the_limit_is_refused() {
    refuses(&"a ".repeat(MAX_INPUT / 2 + 1), "over 1 MiB");
}

#[test]
fn many_parentheses() {
    let text = format!("select {}1{}", "(".repeat(HALF), ")".repeat(HALF));
    assert_eq!(format(&text, TWO), Ok(text.clone()));
}

#[test]
fn many_subqueries_are_bounded() {
    let many = MAX_INPUT / 10;
    let text = format!("select {}1{}", "(select ".repeat(many), ")".repeat(many));
    // The indent stops growing, or the result is refused as too large.
    match format(&text, TWO) {
        Ok(out) => assert!(out.len() <= text.len() * 8 + (64 << 10)),
        Err(error) => assert!(error.contains("too large"), "{error}"),
    }
}

#[test]
fn a_long_line() {
    let text = format!("select {}a from t", "a, ".repeat(MAX_INPUT / 8));
    let out = format(&text, TWO).expect("formats");
    assert!(out.ends_with("  a\nfrom t"));
}

#[test]
fn openers_that_never_close_take_no_square_time() {
    // Nothing is searched to the end of the text more than once a reading.
    for unit in ["[[] ", "/* /* */ ", "[[1]] ", "[a]] ", "$a$ $b$ ", "q'[ "] {
        let text = format!("select {}1", unit.repeat(MAX_INPUT / 16));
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
