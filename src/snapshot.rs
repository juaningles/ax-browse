use crate::error::Result;
use crate::model::node::AxNode;
use crate::model::tree::AxTree;
use crate::protocol::traits::BrowserSession;

pub async fn take_snapshot(session: &dyn BrowserSession) -> Result<AxTree> {
    session.accessibility().get_tree().await
}

pub fn format_tree(tree: &AxTree) -> String {
    let mut out = String::new();
    if let Some(title) = &tree.title {
        out.push_str(&format!("Page: {title}\n"));
    }
    if let Some(url) = &tree.url {
        out.push_str(&format!("URL: {url}\n"));
    }
    out.push('\n');
    format_node(&tree.root, 0, &mut out);
    out
}

fn format_node(node: &AxNode, depth: usize, out: &mut String) {
    let indent = "  ".repeat(depth);
    let role = &node.role;
    let name = node.name.as_deref().unwrap_or("");

    let mut line = format!("{indent}[{role}]");
    if !name.is_empty() {
        line.push_str(&format!(" \"{name}\""));
    }

    let mut state_parts = Vec::new();
    if node.state.disabled {
        state_parts.push("disabled");
    }
    if node.state.hidden {
        state_parts.push("hidden");
    }
    if node.state.busy {
        state_parts.push("busy");
    }
    if node.state.required {
        state_parts.push("required");
    }
    if let Some(expanded) = node.state.expanded {
        state_parts.push(if expanded { "expanded" } else { "collapsed" });
    }
    if let Some(checked) = &node.state.checked {
        state_parts.push(match checked {
            crate::model::state::Tristate::True => "checked",
            crate::model::state::Tristate::False => "unchecked",
            crate::model::state::Tristate::Mixed => "mixed",
        });
    }
    if let Some(level) = node.state.level {
        if !state_parts.is_empty() {
            line.push_str(&format!(" ({})", state_parts.join(", ")));
            line.push_str(&format!(" level={level}"));
        } else {
            line.push_str(&format!(" (level={level})"));
        }
        out.push_str(&line);
        out.push('\n');

        for child in &node.children {
            format_node(child, depth + 1, out);
        }
        return;
    }

    if !state_parts.is_empty() {
        line.push_str(&format!(" ({})", state_parts.join(", ")));
    }

    out.push_str(&line);
    out.push('\n');

    for child in &node.children {
        format_node(child, depth + 1, out);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::protocol::mock::sample_login_tree;

    #[test]
    fn format_tree_produces_readable_output() {
        let tree = sample_login_tree();
        let output = format_tree(&tree);
        assert!(output.contains("Page: Login Page"));
        assert!(output.contains("[button] \"Sign in\""));
        assert!(output.contains("[text-box] \"Email address\""));
        assert!(output.contains("[check-box] \"Remember me\""));
        assert!(output.contains("required"));
    }
}
