use crate::error::{Result, WebAxError};
use crate::model::node::AxNode;
use crate::model::role::AriaRole;
use crate::protocol::traits::BrowserSession;

pub async fn click_node(session: &dyn BrowserSession, node: &AxNode) -> Result<()> {
    ensure_interactable(node)?;
    session.dom().scroll_into_view(node.id).await?;
    session.input().click(node.id).await
}

pub async fn type_into_node(
    session: &dyn BrowserSession,
    node: &AxNode,
    text: &str,
) -> Result<()> {
    ensure_interactable(node)?;
    session.dom().scroll_into_view(node.id).await?;
    session.input().click(node.id).await?;
    session.dom().focus(node.id).await?;
    session.input().type_text(text).await
}

pub async fn select_option_on_node(
    session: &dyn BrowserSession,
    node: &AxNode,
    value: &str,
) -> Result<()> {
    ensure_interactable(node)?;
    session.dom().scroll_into_view(node.id).await?;
    session.input().select_option(node.id, value).await
}

pub async fn set_checked_on_node(
    session: &dyn BrowserSession,
    node: &AxNode,
    checked: bool,
) -> Result<()> {
    ensure_interactable(node)?;
    session.dom().scroll_into_view(node.id).await?;
    session.input().set_checked(node.id, checked).await
}

fn ensure_interactable(node: &AxNode) -> Result<()> {
    if node.state.disabled {
        return Err(WebAxError::NotInteractable {
            reason: format!("{} '{}' is disabled", node.role, node.name.as_deref().unwrap_or("?")),
        });
    }
    if node.state.hidden {
        return Err(WebAxError::NotInteractable {
            reason: format!("{} '{}' is hidden", node.role, node.name.as_deref().unwrap_or("?")),
        });
    }
    Ok(())
}

#[allow(dead_code)]
pub fn is_clickable(node: &AxNode) -> bool {
    matches!(
        node.role,
        AriaRole::Button
            | AriaRole::Link
            | AriaRole::MenuItem
            | AriaRole::MenuItemCheckBox
            | AriaRole::MenuItemRadio
            | AriaRole::Tab
            | AriaRole::TreeItem
            | AriaRole::Option
            | AriaRole::CheckBox
            | AriaRole::Radio
            | AriaRole::Switch
    )
}

#[allow(dead_code)]
pub fn is_typeable(node: &AxNode) -> bool {
    matches!(
        node.role,
        AriaRole::TextBox | AriaRole::SearchBox | AriaRole::ComboBox | AriaRole::SpinButton
    )
}
