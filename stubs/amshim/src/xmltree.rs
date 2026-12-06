pub const ELEMENT: i32 = 1;
pub const TEXT: i32 = 3;
pub const PI: i32 = 7;
pub const COMMENT: i32 = 8;
pub const DOCUMENT: i32 = 9;

pub struct Node {
    pub kind: i32,
    pub name: String,
    pub value: String,
    pub parent: Option<usize>,
    pub children: Vec<usize>,
    pub attrs: Vec<(String, String)>,
}

pub struct Tree { pub nodes: Vec<Node> }

impl Tree {
    pub fn empty() -> Tree { Tree { nodes: vec![Node { kind: DOCUMENT, name: String::new(), value: String::new(), parent: None, children: vec![], attrs: vec![] }] } }

    pub fn parse(text: &str, keep_ws: bool) -> Result<Tree, String> {
        let opt = roxmltree::ParsingOptions { allow_dtd: true, ..Default::default() };
        let doc = roxmltree::Document::parse_with_options(text, opt).map_err(|e| e.to_string())?;
        let mut t = Tree::empty();
        fn qname(n: roxmltree::Node, local: &str, ns: Option<&str>) -> String {
            match ns.and_then(|u| n.lookup_prefix(u)) { Some(p) if !p.is_empty() => format!("{p}:{local}"), _ => local.to_string() }
        }
        fn walk(t: &mut Tree, n: roxmltree::Node, parent: usize, keep_ws: bool) {
            let (kind, name, value) = match n.node_type() {
                roxmltree::NodeType::Element => (ELEMENT, qname(n, n.tag_name().name(), n.tag_name().namespace()), String::new()),
                roxmltree::NodeType::Text => {
                    let s = n.text().unwrap_or("");
                    if !keep_ws && s.trim().is_empty() && n.parent().map_or(false, |p| p.is_element()) && (n.prev_sibling().is_some() || n.next_sibling().is_some()) { return; }
                    (TEXT, String::new(), s.to_string())
                }
                roxmltree::NodeType::Comment => (COMMENT, String::new(), n.text().unwrap_or("").to_string()),
                roxmltree::NodeType::PI => { let p = n.pi().unwrap(); (PI, p.target.to_string(), p.value.unwrap_or("").to_string()) }
                roxmltree::NodeType::Root => return,
            };
            let attrs = n.attributes().map(|a| (qname(n, a.name(), a.namespace()), a.value().to_string())).collect();
            let i = t.nodes.len();
            t.nodes.push(Node { kind, name, value, parent: Some(parent), children: vec![], attrs });
            t.nodes[parent].children.push(i);
            for c in n.children() { walk(t, c, i, keep_ws); }
        }
        for c in doc.root().children() { walk(&mut t, c, 0, keep_ws); }
        Ok(t)
    }

    pub fn name(&self, i: usize) -> &str {
        let n = &self.nodes[i];
        match n.kind { ELEMENT | PI => &n.name, TEXT => "#text", COMMENT => "#comment", _ => "#document" }
    }

    pub fn document_element(&self) -> Option<usize> { self.nodes[0].children.iter().copied().find(|&c| self.nodes[c].kind == ELEMENT) }

    pub fn inner_text(&self, i: usize) -> String {
        let n = &self.nodes[i];
        match n.kind { TEXT => n.value.clone(), COMMENT | PI => n.value.clone(), _ => n.children.iter().map(|&c| if self.nodes[c].kind == COMMENT || self.nodes[c].kind == PI { String::new() } else { self.inner_text(c) }).collect() }
    }

    pub fn sibling(&self, i: usize, d: isize) -> Option<usize> {
        let p = self.nodes[i].parent?;
        let sib = &self.nodes[p].children;
        let k = sib.iter().position(|&c| c == i)? as isize + d;
        if k < 0 { None } else { sib.get(k as usize).copied() }
    }

    pub fn by_tag(&self, i: usize, tag: &str, out: &mut Vec<usize>) {
        for &c in &self.nodes[i].children {
            if self.nodes[c].kind == ELEMENT && (tag == "*" || self.nodes[c].name == tag) { out.push(c); }
            self.by_tag(c, tag, out);
        }
    }

    pub fn xml(&self, i: usize) -> String {
        fn esc(s: &str, attr: bool) -> String {
            let mut o = String::with_capacity(s.len());
            for ch in s.chars() { match ch { '&' => o.push_str("&amp;"), '<' => o.push_str("&lt;"), '>' => o.push_str("&gt;"), '"' if attr => o.push_str("&quot;"), _ => o.push(ch) } }
            o
        }
        let n = &self.nodes[i];
        match n.kind {
            TEXT => esc(&n.value, false),
            COMMENT => format!("<!--{}-->", n.value),
            PI => format!("<?{} {}?>", n.name, n.value),
            ELEMENT => {
                let attrs: String = n.attrs.iter().map(|(k, v)| format!(" {k}=\"{}\"", esc(v, true))).collect();
                if n.children.is_empty() { format!("<{}{attrs}/>", n.name) }
                else { format!("<{}{attrs}>{}</{}>", n.name, n.children.iter().map(|&c| self.xml(c)).collect::<String>(), n.name) }
            }
            _ => n.children.iter().map(|&c| self.xml(c)).collect(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const PLIST: &str = "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<!DOCTYPE plist PUBLIC \"-//Apple//DTD PLIST 1.0//EN\" \"http://www.apple.com/DTDs/PropertyList-1.0.dtd\">\n<plist version=\"1.0\">\n<dict>\n<key>storefronts</key>\n<dict>\n<key>a.b</key>\n<string>143442-3,42 &amp; co</string>\n</dict>\n</dict>\n</plist>\n";

    #[test]
    fn plist_shape() {
        let t = Tree::parse(PLIST, false).unwrap();
        let root = t.document_element().unwrap();
        assert_eq!(t.name(root), "plist");
        assert_eq!(t.nodes[root].attrs, vec![("version".to_string(), "1.0".to_string())]);
        let dict = t.nodes[root].children[0];
        assert_eq!(t.name(dict), "dict");
        let kids: Vec<&str> = t.nodes[dict].children.iter().map(|&c| t.name(c)).collect();
        assert_eq!(kids, ["key", "dict"]);
        let key = t.nodes[dict].children[0];
        assert_eq!(t.inner_text(key), "storefronts");
        assert_eq!(t.sibling(key, 1), Some(t.nodes[dict].children[1]));
        assert_eq!(t.sibling(key, -1), None);
        let mut s = vec![];
        t.by_tag(0, "string", &mut s);
        assert_eq!(t.inner_text(s[0]), "143442-3,42 & co");
        assert_eq!(t.xml(s[0]), "<string>143442-3,42 &amp; co</string>");
    }

    #[test]
    fn whitespace_kept_on_request_and_errors_reported() {
        let t = Tree::parse("<a> <b/> </a>", true).unwrap();
        assert_eq!(t.nodes[t.document_element().unwrap()].children.len(), 3);
        let t = Tree::parse("<a> x </a>", false).unwrap();
        assert_eq!(t.inner_text(1), " x ");
        assert!(Tree::parse("<a>", false).is_err());
    }
}
