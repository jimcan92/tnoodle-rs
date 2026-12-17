//! Port of tnoodle-lib's `svglite` package (a tiny SVG DOM). Serialisation is
//! byte-identical to Java: attribute and style maps iterate in
//! `java.util.HashMap` order and numbers print with JDK 17 `Double.toString`.
//!
//! Java's class hierarchy (Svg, Group, Path, Rectangle, Circle, Ellipse, Text
//! extend Element) is flattened into one [`Element`] type with constructor
//! functions; only `Path` carries extra state ([`Element::is_path`]).
mod color;
mod transform;
pub use color::{Color, InvalidHexColorException};
pub use transform::Transform;

use crate::java::{java_double_to_string, JavaHashMap};
use std::fmt;

/// `"" + d` for a Java double.
pub fn d2s(d: f64) -> String {
    java_double_to_string(d)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Dimension {
    pub width: i32,
    pub height: i32,
}
impl Dimension {
    pub fn new(width: i32, height: i32) -> Self {
        Self { width, height }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Point2D {
    pub x: f64,
    pub y: f64,
}
impl Point2D {
    pub fn new(x: f64, y: f64) -> Self {
        Self { x, y }
    }
}

/// PathIterator segment types.
pub const SEG_MOVETO: usize = 0;
pub const SEG_LINETO: usize = 1;
pub const SEG_CLOSE: usize = 4;
const SVG_LANGUAGE_COMMANDS: &[u8] = b"MLTCZ";

/// One `Path.Command`.
#[derive(Clone, Debug, PartialEq)]
pub struct PathCommand {
    pub kind: usize,
    pub coords: Vec<f64>,
}
impl fmt::Display for PathCommand {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", SVG_LANGUAGE_COMMANDS[self.kind] as char)?;
        for c in &self.coords {
            write!(f, " {}", d2s(*c))?;
        }
        Ok(())
    }
}

/// `svglite.Element` and its subclasses.
#[derive(Clone, Debug)]
pub struct Element {
    tag: String,
    attributes: JavaHashMap<String>,
    style: JavaHashMap<String>,
    children: Vec<Element>,
    content: Option<String>,
    transform: Transform,
    /// `Some` for `Path` elements; the inner `None` is Java's `commands == null`.
    path: Option<Option<Vec<PathCommand>>>,
}

/// `Svg` is an [`Element`] built by [`Element::svg`].
pub type Svg = Element;

impl Element {
    pub fn new(tag: &str) -> Self {
        Self {
            tag: tag.into(),
            attributes: JavaHashMap::new(),
            style: JavaHashMap::new(),
            children: Vec::new(),
            content: None,
            transform: Transform::identity(),
            path: None,
        }
    }

    /// `new Svg(size)`.
    pub fn svg(size: Dimension) -> Self {
        let mut e = Self::new("svg");
        e.set_size(size);
        e.set_attribute("version", "1.1");
        e.set_attribute("xmlns", "http://www.w3.org/2000/svg");
        e
    }

    /// `new Group()`.
    pub fn group() -> Self {
        Self::new("g")
    }

    /// `new Path()`.
    pub fn path() -> Self {
        let mut e = Self::new("path");
        e.path = Some(None);
        e
    }

    /// `new Rectangle(x, y, width, height)`.
    pub fn rectangle(x: f64, y: f64, width: f64, height: f64) -> Self {
        let mut e = Self::new("rect");
        e.set_attribute("x", d2s(x));
        e.set_attribute("y", d2s(y));
        e.set_attribute("width", d2s(width));
        e.set_attribute("height", d2s(height));
        e
    }

    /// `new Ellipse(cx, cy, rx, ry)`.
    pub fn ellipse(cx: f64, cy: f64, rx: f64, ry: f64) -> Self {
        let mut e = Self::new("ellipse");
        e.set_attribute("cx", d2s(cx));
        e.set_attribute("cy", d2s(cy));
        e.set_attribute("rx", d2s(rx));
        e.set_attribute("ry", d2s(ry));
        e
    }

    /// `new Circle(cx, cy, r)` (an ellipse in svglite).
    pub fn circle(cx: f64, cy: f64, r: f64) -> Self {
        Self::ellipse(cx, cy, r, r)
    }

    /// `new Text(text, x, y)`.
    pub fn text(text: &str, x: f64, y: f64) -> Self {
        let mut e = Self::new("text");
        e.set_content(Some(text.into()));
        e.set_attribute("x", d2s(x));
        e.set_attribute("y", d2s(y));
        e
    }

    /// Java copy constructors (`new Element(e)`, `new Path(p)`, ...): maps are
    /// re-sized from their source size, the transform is NOT copied, and
    /// children are copied as plain `Element`s (a child `Path` loses its
    /// commands). The top-level path commands are kept, as `new Path(p)` does.
    pub fn java_copy(&self) -> Self {
        let mut e = self.copy_as_element();
        e.path = self.path.clone();
        e
    }

    fn copy_as_element(&self) -> Self {
        Self {
            tag: self.tag.clone(),
            attributes: JavaHashMap::copy_of(&self.attributes),
            style: JavaHashMap::copy_of(&self.style),
            children: self.children.iter().map(Self::copy_as_element).collect(),
            content: self.content.clone(),
            transform: Transform::identity(),
            path: None,
        }
    }

    pub fn tag(&self) -> &str {
        &self.tag
    }
    pub fn content(&self) -> Option<&str> {
        self.content.as_deref()
    }
    pub fn set_content(&mut self, content: Option<String>) {
        self.content = content;
    }
    pub fn children(&self) -> &[Element] {
        &self.children
    }
    pub fn children_mut(&mut self) -> &mut Vec<Element> {
        &mut self.children
    }
    pub fn append_child(&mut self, child: Element) {
        self.children.push(child);
    }
    pub fn attributes(&self) -> &JavaHashMap<String> {
        &self.attributes
    }
    pub fn get_attribute(&self, key: &str) -> Option<&str> {
        self.attributes.get(key).map(String::as_str)
    }
    pub fn set_attribute(&mut self, key: &str, value: impl Into<String>) {
        self.attributes.put(key, value.into());
    }
    pub fn set_style(&mut self, key: &str, value: impl Into<String>) {
        self.style.put(key, value.into());
    }
    pub fn get_style(&self, key: &str) -> Option<&str> {
        self.style.get(key).map(String::as_str)
    }
    pub fn style(&self) -> &JavaHashMap<String> {
        &self.style
    }

    fn color_to_str(c: Option<Color>) -> String {
        c.map_or_else(|| "none".into(), |c| format!("#{}", c.to_hex()))
    }
    /// `setFill(c)`; `None` is Java's `null` ("none").
    pub fn set_fill(&mut self, c: Option<Color>) {
        self.set_attribute("fill", Self::color_to_str(c));
    }
    /// `setStroke(Color)`; `None` is Java's `null` ("none").
    pub fn set_stroke(&mut self, c: Option<Color>) {
        self.set_attribute("stroke", Self::color_to_str(c));
    }
    /// `setStroke(int strokeWidth, int miterLimit, String lineJoin)`.
    pub fn set_stroke_style(&mut self, stroke_width: i32, miter_limit: i32, line_join: &str) {
        self.set_style("stroke-width", format!("{stroke_width}px"));
        self.set_style("stroke-miterlimit", miter_limit.to_string());
        self.set_style("stroke-linejoin", line_join);
    }

    pub fn to_style_str(&self) -> String {
        self.style
            .iter()
            .map(|(k, v)| format!("{k}:{v};"))
            .collect::<Vec<_>>()
            .join(" ")
    }

    pub fn transform(&mut self, t: &Transform) {
        self.transform.concatenate(t);
    }
    pub fn set_transform(&mut self, t: Option<&Transform>) {
        match t {
            None => self.transform = Transform::identity(),
            Some(t) => self.transform = *t,
        }
    }
    pub fn get_transform(&self) -> Transform {
        self.transform
    }
    pub fn rotate_about(&mut self, radians: f64, anchor_x: f64, anchor_y: f64) {
        self.transform.rotate_about(radians, anchor_x, anchor_y);
    }
    pub fn rotate(&mut self, radians: f64) {
        self.transform.rotate(radians);
    }
    /// `Element.translate` changes the transform; `Path.translate` overrides
    /// it and moves the path's coordinates instead.
    pub fn translate(&mut self, x: f64, y: f64) {
        match &mut self.path {
            Some(commands) => {
                for c in commands.iter_mut().flatten() {
                    if c.kind == SEG_MOVETO || c.kind == SEG_LINETO {
                        c.coords[0] += x;
                        c.coords[1] += y;
                    }
                }
            }
            None => self.transform.translate(x, y),
        }
    }

    pub fn is_path(&self) -> bool {
        self.path.is_some()
    }
    fn commands_mut(&mut self) -> &mut Option<Vec<PathCommand>> {
        self.path.as_mut().expect("not a Path element")
    }
    /// `Path.moveTo`.
    pub fn move_to(&mut self, x: f64, y: f64) {
        self.commands_mut()
            .get_or_insert_with(Vec::new)
            .push(PathCommand {
                kind: SEG_MOVETO,
                coords: vec![x, y],
            });
    }
    /// `Path.lineTo`; panics before the first `move_to` (Java: NullPointerException).
    pub fn line_to(&mut self, x: f64, y: f64) {
        self.commands_mut()
            .as_mut()
            .expect("First command must be moveTo")
            .push(PathCommand {
                kind: SEG_LINETO,
                coords: vec![x, y],
            });
    }
    /// `Path.closePath`; panics before the first `move_to`.
    pub fn close_path(&mut self) {
        self.commands_mut()
            .as_mut()
            .expect("First command must be moveTo")
            .push(PathCommand {
                kind: SEG_CLOSE,
                coords: Vec::new(),
            });
    }
    /// `Path.getPathIterator` equivalent: the commands in order.
    pub fn path_commands(&self) -> &[PathCommand] {
        self.path.as_ref().and_then(Option::as_deref).unwrap_or(&[])
    }
    /// `Path.getD`.
    pub fn get_d(&self) -> String {
        self.path_commands()
            .iter()
            .map(ToString::to_string)
            .collect::<Vec<_>>()
            .join(" ")
    }

    /// `Svg.setSize`.
    pub fn set_size(&mut self, size: Dimension) {
        self.set_attribute("width", format!("{}px", size.width));
        self.set_attribute("height", format!("{}px", size.height));
        self.set_attribute("viewBox", format!("0 0 {} {}", size.width, size.height));
    }
    /// `Svg.getSize`.
    pub fn get_size(&self) -> Option<Dimension> {
        let parse = |k: &str| self.get_attribute(k)?.replace("px", "").parse().ok();
        Some(Dimension::new(parse("width")?, parse("height")?))
    }

    fn build_string(&self, sb: &mut String, level: usize) {
        // Path.buildString first stores its "d" attribute. Java mutates the
        // element; the port inserts into a copy, which serialises identically.
        let with_d;
        let attributes = if self.path.is_some() {
            let mut a = self.attributes.clone();
            a.put("d", self.get_d());
            with_d = a;
            &with_d
        } else {
            &self.attributes
        };
        sb.extend(std::iter::repeat_n('\t', level));
        sb.push('<');
        sb.push_str(&self.tag);
        for (k, v) in attributes.iter() {
            sb.push(' ');
            sb.push_str(k);
            sb.push_str("=\"");
            sb.push_str(&escape_xml(v));
            sb.push('"');
        }
        if !self.style.is_empty() {
            sb.push_str(" style=\"");
            sb.push_str(&escape_xml(&self.to_style_str()));
            sb.push('"');
        }
        if !self.transform.is_identity() {
            sb.push_str(" transform=\"");
            sb.push_str(&escape_xml(&self.transform.to_svg_transform()));
            sb.push('"');
        }
        sb.push('>');
        if let Some(c) = &self.content {
            sb.push_str(&escape_xml(c));
        }
        for child in &self.children {
            sb.push('\n');
            child.build_string(sb, level + 1);
        }
        sb.push('\n');
        sb.extend(std::iter::repeat_n('\t', level));
        sb.push_str("</");
        sb.push_str(&self.tag);
        sb.push('>');
    }
}

fn escape_xml(value: &str) -> String {
    let mut out = String::with_capacity(value.len());
    for ch in value.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&apos;"),
            _ => out.push(ch),
        }
    }
    out
}

impl fmt::Display for Element {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut sb = String::new();
        self.build_string(&mut sb, 0);
        f.write_str(&sb)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rect_and_group_serialisation() {
        let mut svg = Element::svg(Dimension::new(90, 68));
        let mut r = Element::rectangle(2.0, 24.0, 10.0, 10.0);
        r.set_fill(Some(Color::RED));
        r.set_stroke(Some(Color::BLACK));
        svg.append_child(r);
        let mut g = Element::group();
        g.children_mut().append(svg.children_mut());
        g.translate(0.5, 0.5);
        svg.append_child(g);
        assert_eq!(
            svg.to_string(),
            "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 90 68\" width=\"90px\" version=\"1.1\" height=\"68px\">\n\
             \t<g transform=\"matrix(1.0,0.0,0.0,1.0,0.5,0.5)\">\n\
             \t\t<rect x=\"2.0\" width=\"10.0\" y=\"24.0\" fill=\"#ff0000\" stroke=\"#000000\" height=\"10.0\">\n\
             \t\t</rect>\n\
             \t</g>\n\
             </svg>"
        );
    }

    #[test]
    fn path_d_and_translate() {
        let mut p = Element::path();
        p.move_to(0.0, 0.5);
        p.line_to(1.0, 2.0);
        p.close_path();
        p.translate(1.0, 1.0);
        assert_eq!(p.get_d(), "M 1.0 1.5 L 2.0 3.0 Z");
        assert!(p.get_transform().is_identity());
        assert!(p
            .to_string()
            .starts_with("<path d=\"M 1.0 1.5 L 2.0 3.0 Z\">"));
    }
}
