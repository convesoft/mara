//! Markers at the grammar level: from the comments, attributes and declarations that a grammar
//! found in a file, the markers of its comments and the declaration that owns each marker and each
//! line.

use std::collections::{HashMap, HashSet};
use std::ops::Range;

/// What a grammar found in one file, as byte ranges of its contents. The host parses; the
/// engine reads markers and owners from the result.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Syntax {
    /// The comment nodes (`comment`, `line_comment`, `block_comment`), none inside another.
    pub comments: Vec<Range<usize>>,
    /// The attribute, decorator and annotation nodes.
    pub attributes: Vec<Range<usize>>,
    /// The declarations that the grammar's `tags.scm` defines.
    pub declarations: Vec<SyntaxDeclaration>,
    /// The tests, once each match: the same test can be there twice.
    pub tests: Vec<NamedTest>,
    /// The nodes whose tests the runner does not run, as the body of a function in Python.
    pub excluded: Vec<Range<usize>>,
    /// The modules or suites that can hold tests.
    pub namespaces: Vec<Named>,
    /// The modules whose file the source names.
    pub modules: Vec<NamedModule>,
}

/// A test of a test query.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NamedTest {
    pub test: Named,
    /// Whether its cases can have other names, as those of a table do.
    pub derived: bool,
}

/// A module of a test query that names its file, as Rust's `#[path = "…"] mod name;` does.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NamedModule {
    pub module: Named,
    /// As written, relative to the directory of the source file.
    pub file: String,
}

/// A module that a file declares outside every other, with the file it names.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TestModule {
    pub name: String,
    pub file: String,
    /// 1-based.
    pub line: usize,
}

/// A node of a test query with the text of its name.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Named {
    pub name: String,
    pub range: Range<usize>,
}

/// A test of a file at the grammar level.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Test {
    pub name: String,
    /// The names of the namespaces that contain it, the outer one first, joined with `::`.
    pub suite: String,
    /// Whether its cases can have other names, as those of a table do.
    pub derived: bool,
    /// 1-based.
    pub first_line: usize,
    pub last_line: usize,
    /// 1 for the first test that starts on this line with this suite and name, then one more for
    /// each later one.
    pub occurrence: usize,
}

/// A node that `tags.scm` captures as a definition.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SyntaxDeclaration {
    /// The text of its `@name` capture.
    pub name: String,
    pub range: Range<usize>,
    /// Where the node's parent starts, `None` for the file's root.
    pub parent_start: Option<usize>,
}

/// What owns a marker or a line.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Owner {
    /// At the basic level: the marker's line, or the line named.
    Line(usize),
    /// At the grammar level: the whole file.
    File,
    /// At the grammar level: the declaration at this index of the file's [`Outline`].
    Declaration(usize),
}

/// A declaration of a file at the grammar level.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Declaration {
    pub name: String,
    /// 1-based.
    pub first_line: usize,
    pub last_line: usize,
    range: Range<usize>,
    /// The declaration that contains this one.
    parent: Option<usize>,
}

/// A comment or attribute node with its owner.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Run {
    range: Range<usize>,
    owner: Owner,
}

/// The declarations of a file at the grammar level, and what tells the owner of each line.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Outline {
    /// By start, the outer one first where two start together.
    pub declarations: Vec<Declaration>,
    /// By start, each once.
    pub tests: Vec<Test>,
    /// By start, each once.
    pub modules: Vec<TestModule>,
    /// The comment and attribute nodes, by start.
    runs: Vec<Run>,
    /// Per line, the offset of its first byte that is no space or tab, else of its end.
    first_text: Vec<usize>,
    /// Where each declaration's parent node starts.
    parent_starts: Vec<Option<usize>>,
}

/// The offsets at which the lines of `contents` start; a last line without a line feed counts,
/// and empty contents have none.
pub(super) fn line_starts(contents: &[u8]) -> Vec<usize> {
    let mut starts = Vec::new();
    if !contents.is_empty() {
        starts.push(0);
    }
    for (at, &byte) in contents.iter().enumerate() {
        if byte == b'\n' && at + 1 < contents.len() {
            starts.push(at + 1);
        }
    }
    starts
}

// @mara implements REQ-TEST-DECLARATIONS
/// The tests of `collected` by start, each with the namespaces of `syntax` around it, by a sweep
/// over the nesting of their ranges.
fn tests(
    syntax: &Syntax,
    collected: &[&NamedTest],
    cut: &dyn Fn(&Range<usize>) -> Range<usize>,
    line_of: &dyn Fn(usize) -> usize,
    contents: &[u8],
) -> Vec<Test> {
    // A name, and for a test whether its cases can have others.
    let tests = collected
        .iter()
        .map(|test| (&test.test, Some(test.derived)));
    let namespaces = syntax.namespaces.iter().map(|space| (space, None));
    let mut found: Vec<(Range<usize>, &str, Option<bool>)> = tests
        .chain(namespaces)
        .map(|(named, test)| (cut(&named.range), named.name.as_str(), test))
        .filter(|(range, ..)| !range.is_empty())
        .collect();
    // A namespace first, and of the matches of one test one that says `derived`.
    found.sort_by_key(|&(ref range, name, test)| {
        let end = std::cmp::Reverse(range.end);
        (range.start, end, test.is_some(), name, test != Some(true))
    });
    found.dedup_by(|later, earlier| {
        (&later.0, later.1, later.2.is_some()) == (&earlier.0, earlier.1, earlier.2.is_some())
    });
    let mut open: Vec<(usize, &str)> = Vec::new();
    let mut tests: Vec<Test> = Vec::new();
    let mut occurrences: HashMap<(usize, String, &str), usize> = HashMap::new();
    // Where a node ends, and its last text. Nodes inside each other can end together.
    let mut last = (0, 0);
    for (range, name, test) in found {
        while open.last().is_some_and(|&(end, _)| end <= range.start) {
            open.pop();
        }
        if let Some(derived) = test {
            let names: Vec<&str> = open.iter().map(|&(_, name)| name).collect();
            let (suite, first_line) = (names.join("::"), line_of(range.start));
            let occurrence = (occurrences.entry((first_line, suite.clone(), name)))
                .and_modify(|count| *count += 1)
                .or_insert(1);
            if last.0 != range.end {
                let length = contents[range.clone()].trim_ascii_end().len();
                last = (range.end, range.start + length);
            }
            tests.push(Test {
                name: name.to_owned(),
                suite,
                derived,
                first_line,
                last_line: line_of(last.1.saturating_sub(1).max(range.start)),
                occurrence: *occurrence,
            });
        } else {
            open.push((range.end, name));
        }
    }
    tests
}

/// The tests of `syntax` that no excluded node contains, by start, and the others.
fn collected<'s>(
    syntax: &'s Syntax,
    cut: &dyn Fn(&Range<usize>) -> Range<usize>,
) -> (Vec<&'s NamedTest>, Vec<&'s NamedTest>) {
    let mut found: Vec<&NamedTest> = syntax.tests.iter().collect();
    found.sort_by_key(|test| cut(&test.test.range).start);
    let mut excluded: Vec<Range<usize>> = syntax.excluded.iter().map(cut).collect();
    excluded.sort_by_key(|range| range.start);
    let (mut excluded, mut inside) = (excluded.into_iter().peekable(), 0);
    found.into_iter().partition(|test| {
        let start = cut(&test.test.range).start;
        while let Some(node) = excluded.next_if(|node| node.start <= start) {
            inside = inside.max(node.end);
        }
        inside <= start
    })
}

/// The modules of `syntax` by start that no namespace contains: inside one, the directory that a
/// path starts from depends on how the crate reaches the file.
fn modules(
    syntax: &Syntax,
    cut: &dyn Fn(&Range<usize>) -> Range<usize>,
    line_of: &dyn Fn(usize) -> usize,
) -> Vec<TestModule> {
    let mut found: Vec<(Range<usize>, &NamedModule)> = (syntax.modules.iter())
        .map(|named| (cut(&named.module.range), named))
        .filter(|(range, _)| !range.is_empty())
        .collect();
    found.sort_by_key(|(range, _)| (range.start, range.end));
    found.dedup();
    let mut spaces: Vec<Range<usize>> = syntax.namespaces.iter().map(|s| cut(&s.range)).collect();
    spaces.sort_by_key(|range| range.start);
    let (mut spaces, mut inside) = (spaces.into_iter().peekable(), 0);
    let mut modules = Vec::new();
    for (range, named) in found {
        while let Some(space) = spaces.next_if(|space| space.start <= range.start) {
            inside = inside.max(space.end);
        }
        if inside <= range.start {
            modules.push(TestModule {
                name: named.module.name.clone(),
                file: named.file.clone(),
                line: line_of(range.start),
            });
        }
    }
    modules
}

/// A comment and the text around it, so that no declaration that contains it reads the blank space
/// beside it again.
struct Trailing {
    start: usize,
    /// Its column when it is the first text of its line.
    column: Option<usize>,
    /// Where the text before it ends, and where that after it starts.
    before: usize,
    after: usize,
}

/// Where the declaration at `range`, which starts in `column`, ends without the comments at its end
/// that are indented no deeper than it. In a language that nests by indentation, a grammar can put
/// the comment above the next declaration, or one at the end of the file, inside the declaration
/// before it.
fn own_end(comments: &[Trailing], range: &Range<usize>, column: usize) -> usize {
    let mut end = range.end;
    let inside = comments.partition_point(|comment| comment.start < end);
    for comment in comments[..inside].iter().rev() {
        let outside = comment.column.is_some_and(|own| own <= column);
        if !outside || comment.start <= range.start || comment.after < end {
            break;
        }
        end = comment.before.max(range.start);
    }
    end
}

impl Outline {
    // @mara implements REQ-CODE-MARKER-LINKS
    /// The outline of `contents`, whose lines start at `starts`, from what a grammar found in
    /// it. Ranges outside the contents are cut to them, and empty ones are dropped.
    pub(super) fn new(contents: &[u8], starts: &[usize], syntax: &Syntax) -> Outline {
        let length = contents.len();
        let cut = |range: &Range<usize>| range.start.min(length)..range.end.min(length);
        let first_text: Vec<usize> = starts
            .iter()
            .map(|&start| {
                let line = &contents[start..];
                let end = line.iter().position(|&b| b == b'\n').unwrap_or(line.len());
                let text = line[..end].iter().position(|&b| !matches!(b, b' ' | b'\t'));
                start + text.unwrap_or(end)
            })
            .collect();
        let line_of = |at: usize| starts.partition_point(|&start| start <= at).max(1);
        let column = |at: usize| at - starts[line_of(at) - 1];
        let blank = |byte: &&u8| byte.is_ascii_whitespace();
        let mut comments: Vec<Trailing> = (syntax.comments.iter().map(cut))
            .filter(|range| !range.is_empty())
            .map(|Range { start, end }| Trailing {
                start,
                column: (first_text[line_of(start) - 1] == start).then(|| column(start)),
                before: start - contents[..start].iter().rev().take_while(blank).count(),
                after: end + contents[end..].iter().take_while(blank).count(),
            })
            .collect();
        comments.sort_by_key(|comment| comment.start);

        let mut runs: Vec<Run> = (syntax.comments.iter())
            .chain(&syntax.attributes)
            .map(cut)
            .filter(|range| !range.is_empty())
            .map(|range| Run {
                range,
                owner: Owner::File,
            })
            .collect();
        runs.sort_by_key(|run| (run.range.start, std::cmp::Reverse(run.range.end)));
        runs.dedup_by(|later, earlier| later.range == earlier.range);
        // Where the text after each run continues: the first byte that is no blank space and
        // in no comment or attribute. Resolved from the last run back, each run once, so that
        // a long run of comments costs linear work.
        let count = runs.len();
        let mut next = vec![0; count];
        for index in (0..count).rev() {
            let mut at = runs[index].range.end;
            while contents.get(at).is_some_and(u8::is_ascii_whitespace) {
                at += 1;
            }
            let following = runs.partition_point(|run| run.range.start < at);
            next[index] = match runs.get(following) {
                Some(run) if run.range.start == at && following > index => next[following],
                _ => at,
            };
        }

        // A test that starts with its attributes, as a decorated function in Python, is one
        // declaration with the function below them. By where that starts, the range of the test.
        let (mut collected, others) = collected(syntax, &cut);
        let after_attributes = |start: usize| {
            let run = runs.partition_point(|run| run.range.start < start);
            let starts = runs.get(run).is_some_and(|run| run.range.start == start);
            starts.then(|| next[run])
        };
        let below = |test: &&NamedTest| {
            let range = cut(&test.test.range);
            Some((after_attributes(range.start)?, range))
        };
        let whole: HashMap<usize, Range<usize>> = collected.iter().filter_map(below).collect();
        // Of a function that is no test, only the declaration below its attributes counts.
        let no_test: HashSet<Range<usize>> = others
            .iter()
            .filter_map(below)
            .map(|(_, range)| range)
            .collect();
        let below_attributes = |range: &Range<usize>| {
            (whole.get(&range.start)).is_some_and(|test| test.end == range.end)
        };
        collected.retain(|test| !below_attributes(&cut(&test.test.range)));

        let mut found: Vec<(Range<usize>, &SyntaxDeclaration)> = syntax
            .declarations
            .iter()
            .map(|declaration| (cut(&declaration.range), declaration))
            .filter(|(range, _)| {
                !range.is_empty() && !below_attributes(range) && !no_test.contains(range)
            })
            .collect();
        found.sort_by_key(|(range, _)| (range.start, std::cmp::Reverse(range.end)));
        found.dedup_by(|later, earlier| later.0 == earlier.0);
        // Each declaration's parent and end, by a sweep over the nesting of their ranges. A
        // declaration ends where its parent does at the latest, so that the blank space and the
        // comments cut from the parent are not visited again.
        let mut declarations = Vec::with_capacity(found.len());
        let mut parent_starts = Vec::with_capacity(found.len());
        // The declarations that start with their attributes, as a decorated test and an annotated
        // Apex method do, by where the text after those starts.
        let mut attributed = HashMap::new();
        let mut open: Vec<usize> = Vec::new();
        for (mut range, declaration) in found {
            while open.last().is_some_and(|&index: &usize| {
                let open: &Declaration = &declarations[index];
                open.range.end <= range.start
            }) {
                open.pop();
            }
            let index = declarations.len();
            if let Some(&parent) = open.last() {
                range.end = range.end.min(declarations[parent].range.end);
            }
            range.end = range.start + contents[range.clone()].trim_ascii_end().len();
            range.end = own_end(&comments, &range, column(range.start));
            // The outermost of those that start there, as where no attributes come first.
            if let Some(below) = after_attributes(range.start).filter(|at| range.contains(at)) {
                attributed.entry(below).or_insert(index);
            }
            declarations.push(Declaration {
                name: declaration.name.clone(),
                first_line: line_of(range.start),
                last_line: line_of(range.end.saturating_sub(1).max(range.start)),
                parent: open.last().copied(),
                range,
            });
            parent_starts.push(declaration.parent_start);
            open.push(index);
        }

        let tests = tests(syntax, &collected, &cut, &line_of, contents);
        let modules = modules(syntax, &cut, &line_of);
        let mut outline = Outline {
            declarations,
            tests,
            modules,
            runs,
            first_text,
            parent_starts,
        };
        for index in 0..count {
            let range = outline.runs[index].range.clone();
            let line = line_of(range.start);
            let owner = if outline.first_text[line - 1] != range.start {
                // Any run at the line's first text starts earlier, so its owner is known.
                outline.owner(line)
            } else {
                let next = next[index];
                let attributed = || attributed.get(&next).copied().map(Owner::Declaration);
                (outline.preceded(next, line_of(next)))
                    .or_else(attributed)
                    .unwrap_or_else(|| outline.containing(range.start))
            };
            outline.runs[index].owner = owner;
        }
        outline
    }

    /// The declaration that starts at `at`, on line `line`, or whose parent node starts there
    /// and which starts on the same line, as a function in an `export` statement does.
    fn preceded(&self, at: usize, line: usize) -> Option<Owner> {
        let index = (self.declarations).partition_point(|declaration| declaration.range.start < at);
        let declaration = self.declarations.get(index)?;
        let in_parent = self.parent_starts[index] == Some(at) && declaration.first_line == line;
        (declaration.range.start == at || in_parent).then_some(Owner::Declaration(index))
    }

    /// The innermost declaration that contains the byte at `at`, else the file. Declarations
    /// nest, so it is the last one that starts at or before `at`, or one of its ancestors.
    fn containing(&self, at: usize) -> Owner {
        let after =
            (self.declarations).partition_point(|declaration| declaration.range.start <= at);
        let mut current = after.checked_sub(1);
        while let Some(index) = current {
            if self.declarations[index].range.end > at {
                return Owner::Declaration(index);
            }
            current = self.declarations[index].parent;
        }
        Owner::File
    }

    /// The owner of a marker in the comment that starts at `start`.
    pub(super) fn comment_owner(&self, start: usize) -> Owner {
        let index = self.runs.partition_point(|run| run.range.start < start);
        match self.runs.get(index) {
            Some(run) if run.range.start == start => run.owner,
            _ => self.containing(start),
        }
    }

    /// The owner of line `line`, 1-based, which the file has: that of the comment or attribute
    /// its text starts in, else the declaration its text starts, or starts the parent of on that
    /// line, else the innermost declaration that contains its text, else the file.
    pub fn owner(&self, line: usize) -> Owner {
        let Some(&at) = self.first_text.get(line.wrapping_sub(1)) else {
            return Owner::File;
        };
        let index = self.runs.partition_point(|run| run.range.start <= at);
        match index.checked_sub(1).map(|index| &self.runs[index]) {
            Some(run) if run.range.end > at => run.owner,
            _ => (self.preceded(at, line)).unwrap_or_else(|| self.containing(at)),
        }
    }
}
