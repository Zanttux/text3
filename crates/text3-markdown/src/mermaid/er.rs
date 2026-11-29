//! Mermaid `erDiagram`: entities with attribute blocks and relationships
//! in crow's-foot notation, laid out like class diagrams.
//!
//! Supported: `NAME`, `NAME["Label"]`, `NAME { type name PK, FK "comment" }`
//! (one attribute per line; keys PK, FK and UK; comments are not drawn),
//! relationships `A ||--o{ B : label` (or `: "label"`) with ends `|o`,
//! `||`, `}o`, `}|` on the left and `o|`, `||`, `o{`, `|{` on the right,
//! `--` identifying (solid) and `..` non-identifying (dashed), and
//! `direction`. Anything else makes the diagram unsupported.

use super::class::{Class, ClassDiagram, Classifier, End, Member, Relation};
use super::{
    Direction, Edge, Error, Flowchart, Head, MAX_EDGES, MAX_NODES, Node, Shape, Stroke,
    header_line, strip_comment, truncate,
};

/// One end of a relationship: how many on that side.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Card {
    ZeroOrOne,
    ExactlyOne,
    ZeroOrMany,
    OneOrMany,
}

impl Card {
    /// The most on this side is many (a crow's foot at the box).
    pub fn many(self) -> bool {
        matches!(self, Card::ZeroOrMany | Card::OneOrMany)
    }

    /// The least on this side is zero (a circle).
    pub fn optional(self) -> bool {
        matches!(self, Card::ZeroOrOne | Card::ZeroOrMany)
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Attribute {
    pub ty: String,
    pub name: String,
    /// "PK, FK" as written order.
    pub keys: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ErDiagram {
    /// Entities as classes (name; attribute rows sized for the layout)
    /// and relations, for the class layout.
    pub cd: ClassDiagram,
    pub attributes: Vec<Vec<Attribute>>,
    /// Per relation: (from end, to end).
    pub cards: Vec<(Card, Card)>,
}

fn left_card(s: &str) -> Option<Card> {
    Some(match s {
        "|o" => Card::ZeroOrOne,
        "||" => Card::ExactlyOne,
        "}o" => Card::ZeroOrMany,
        "}|" => Card::OneOrMany,
        _ => return None,
    })
}

fn right_card(s: &str) -> Option<Card> {
    Some(match s {
        "o|" => Card::ZeroOrOne,
        "||" => Card::ExactlyOne,
        "o{" => Card::ZeroOrMany,
        "|{" => Card::OneOrMany,
        _ => return None,
    })
}

/// `NAME` or `NAME["Label"]`: (id, shown name).
fn entity_name(s: &str) -> Option<(String, String)> {
    let s = s.trim();
    if let Some((id, rest)) = s.split_once('[') {
        let label = rest.strip_suffix(']')?.trim().trim_matches('"');
        let id = id.trim();
        return valid(id).then(|| (id.to_owned(), truncate(label)));
    }
    valid(s).then(|| (s.to_owned(), truncate(s)))
}

fn valid(id: &str) -> bool {
    !id.is_empty()
        && id
            .chars()
            .all(|c| c.is_alphanumeric() || c == '_' || c == '-')
}

struct Parser {
    direction: Direction,
    ids: Vec<String>,
    names: Vec<String>,
    attributes: Vec<Vec<Attribute>>,
    rels: Vec<(usize, usize, Card, Card, bool, Option<String>)>,
}

impl Parser {
    fn entity(&mut self, id: String, name: String) -> Result<usize, Error> {
        if let Some(i) = self.ids.iter().position(|x| *x == id) {
            if name != id {
                self.names[i] = name;
            }
            return Ok(i);
        }
        if self.ids.len() >= MAX_NODES {
            return Err(Error::TooLarge);
        }
        self.ids.push(id);
        self.names.push(name);
        self.attributes.push(Vec::new());
        Ok(self.ids.len() - 1)
    }
}

pub fn parse(src: &str) -> Result<ErDiagram, Error> {
    let Some((head_line, head)) = header_line(src) else {
        return Err(Error::UnsupportedType);
    };
    if head.split_whitespace().next() != Some("erDiagram") {
        return Err(Error::UnsupportedType);
    }
    if head != "erDiagram" {
        return Err(Error::Unsupported {
            line: head_line + 1,
        });
    }
    let mut p = Parser {
        direction: Direction::Down,
        ids: Vec::new(),
        names: Vec::new(),
        attributes: Vec::new(),
        rels: Vec::new(),
    };
    let mut body: Option<usize> = None;
    for (i, raw) in src.lines().enumerate().skip(head_line + 1) {
        let line = strip_comment(raw).trim();
        if line.is_empty() {
            continue;
        }
        let bad = Error::Unsupported { line: i + 1 };
        if let Some(e) = body {
            if line == "}" {
                body = None;
                continue;
            }
            // `type name [keys] ["comment"]`
            let no_comment = match line.find('"') {
                Some(q) => line[..q].trim(),
                None => line,
            };
            let mut words = no_comment.split_whitespace();
            let (Some(ty), Some(name)) = (words.next(), words.next()) else {
                return Err(bad);
            };
            let keys: Vec<String> = words
                .collect::<Vec<_>>()
                .join(" ")
                .split(',')
                .map(|k| k.trim().to_owned())
                .filter(|k| !k.is_empty())
                .collect();
            if keys
                .iter()
                .any(|k| !matches!(k.as_str(), "PK" | "FK" | "UK"))
            {
                return Err(bad);
            }
            p.attributes[e].push(Attribute {
                ty: truncate(ty),
                name: truncate(name),
                keys: keys.join(", "),
            });
            continue;
        }
        if let Some(d) = line.strip_prefix("direction ") {
            p.direction = super::direction(d.trim()).ok_or(bad)?;
            continue;
        }
        if let Some(name) = line.strip_suffix('{') {
            let (id, shown) = entity_name(name).ok_or(bad)?;
            body = Some(p.entity(id, shown)?);
            continue;
        }
        // An entity alone, possibly `NAME["Label with spaces"]`.
        if !line.contains(':')
            && let Some((id, shown)) = entity_name(line)
        {
            p.entity(id, shown)?;
            continue;
        }
        // A relationship: A <ends> B : label
        let (left, label) = match line.split_once(':') {
            Some((l, t)) => (l.trim(), Some(t.trim().trim_matches('"').to_owned())),
            None => (line, None),
        };
        let words: Vec<&str> = left.split_whitespace().collect();
        match words.as_slice() {
            [one] => {
                if label.is_some() {
                    return Err(bad);
                }
                let (id, shown) = entity_name(one).ok_or(bad)?;
                p.entity(id, shown)?;
            }
            [a, rel, b] if rel.len() == 6 => {
                let (l, mid, r) = (&rel[..2], &rel[2..4], &rel[4..]);
                let identifying = match mid {
                    "--" => true,
                    ".." => false,
                    _ => return Err(bad),
                };
                let (Some(lc), Some(rc)) = (left_card(l), right_card(r)) else {
                    return Err(bad);
                };
                let (ai, an) = entity_name(a).ok_or(bad)?;
                let (bi, bn) = entity_name(b).ok_or(bad)?;
                let from = p.entity(ai, an)?;
                let to = p.entity(bi, bn)?;
                if p.rels.len() >= MAX_EDGES {
                    return Err(Error::TooLarge);
                }
                p.rels
                    .push((from, to, lc, rc, identifying, label.map(|t| truncate(&t))));
            }
            _ => return Err(bad),
        }
    }
    if let Some(e) = body {
        let _ = e;
        return Err(Error::Unsupported {
            line: head_line + 1,
        });
    }
    if p.ids.is_empty() {
        return Err(Error::Unsupported {
            line: head_line + 1,
        });
    }
    // The class layout sizes boxes from member text: reserve room for the
    // three columns with wide gaps.
    let classes: Vec<Class> = p
        .ids
        .iter()
        .zip(&p.names)
        .zip(&p.attributes)
        .map(|((id, name), attrs)| Class {
            id: id.clone(),
            name: name.clone(),
            annotation: None,
            attributes: attrs
                .iter()
                .map(|a| Member {
                    text: format!("{}      {}      {}  ", a.ty, a.name, a.keys),
                    classifier: Classifier::None,
                })
                .collect(),
            methods: Vec::new(),
        })
        .collect();
    let relations: Vec<Relation> = p
        .rels
        .iter()
        .map(|(from, to, _, _, identifying, label)| Relation {
            from: *from,
            to: *to,
            from_end: End::None,
            to_end: End::None,
            dashed: !identifying,
            label: label.clone(),
            from_card: None,
            to_card: None,
        })
        .collect();
    let nodes: Vec<Node> = classes
        .iter()
        .map(|c| Node {
            id: c.id.clone(),
            label: c.name.clone(),
            shape: Shape::Rect,
            subgraph: None,
        })
        .collect();
    let edges: Vec<Edge> = relations
        .iter()
        .map(|r| Edge {
            from: r.from,
            to: r.to,
            label: r.label.clone(),
            stroke: if r.dashed {
                Stroke::Dotted
            } else {
                Stroke::Solid
            },
            head: Head::None,
            tail: Head::None,
            from_group: None,
            to_group: None,
        })
        .collect();
    let cards = p.rels.iter().map(|r| (r.2, r.3)).collect();
    Ok(ErDiagram {
        cd: ClassDiagram {
            classes,
            relations,
            notes: Vec::new(),
            graph: Flowchart {
                direction: p.direction,
                nodes,
                edges,
                subgraphs: Vec::new(),
            },
        },
        attributes: p.attributes,
        cards,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn entities_attributes_and_relationships() {
        let d = parse(
            "erDiagram\n  CUSTOMER ||--o{ ORDER : places\n  ORDER ||--|{ LINE-ITEM : contains\n  CUSTOMER }|..|{ DELIVERY-ADDRESS : uses\n  CUSTOMER {\n    string name PK \"the key\"\n    string email UK\n    int custId PK, FK\n  }\n  P[\"Product item\"]\n",
        )
        .unwrap();
        assert_eq!(d.cd.classes.len(), 5);
        assert_eq!(d.cd.relations.len(), 3);
        assert_eq!(d.cards[0], (Card::ExactlyOne, Card::ZeroOrMany));
        assert!(d.cd.relations[2].dashed);
        assert_eq!(d.attributes[0][2].keys, "PK, FK");
        assert_eq!(d.cd.classes[4].name, "Product item");
        assert_eq!(d.cd.relations[0].label.as_deref(), Some("places"));
    }

    #[test]
    fn rejects_unknown_syntax() {
        assert_eq!(
            parse("erDiagram\nA <-> B : x\n"),
            Err(Error::Unsupported { line: 2 })
        );
        assert_eq!(
            parse("erDiagram\nA {\nstring n XK\n}\n"),
            Err(Error::Unsupported { line: 3 })
        );
        assert_eq!(
            parse("erDiagram\nA {\nstring n\n"),
            Err(Error::Unsupported { line: 1 })
        );
        assert_eq!(parse("graph TD\nA-->B"), Err(Error::UnsupportedType));
    }
}
