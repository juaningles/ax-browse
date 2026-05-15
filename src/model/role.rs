#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum AriaRole {
    // Document structure
    Application,
    Article,
    Banner,
    Blockquote,
    Complementary,
    ContentInfo,
    Definition,
    Directory,
    Document,
    Feed,
    Figure,
    Form,
    Generic,
    Group,
    Heading,
    Img,
    List,
    ListItem,
    Main,
    Math,
    Navigation,
    Note,
    Presentation,
    Region,
    Separator,
    Toolbar,

    // Widget
    Alert,
    AlertDialog,
    Button,
    Cell,
    CheckBox,
    ColumnHeader,
    ComboBox,
    Dialog,
    Grid,
    GridCell,
    Link,
    ListBox,
    Log,
    Marquee,
    Menu,
    MenuBar,
    MenuItem,
    MenuItemCheckBox,
    MenuItemRadio,
    Option,
    ProgressBar,
    Radio,
    RadioGroup,
    Row,
    RowGroup,
    RowHeader,
    ScrollBar,
    Search,
    SearchBox,
    Slider,
    SpinButton,
    Status,
    Switch,
    Tab,
    Table,
    TabList,
    TabPanel,
    TextBox,
    Timer,
    Tree,
    TreeGrid,
    TreeItem,

    Unknown(String),
}

impl AriaRole {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Application => "application",
            Self::Article => "article",
            Self::Banner => "banner",
            Self::Blockquote => "blockquote",
            Self::Complementary => "complementary",
            Self::ContentInfo => "content-info",
            Self::Definition => "definition",
            Self::Directory => "directory",
            Self::Document => "document",
            Self::Feed => "feed",
            Self::Figure => "figure",
            Self::Form => "form",
            Self::Generic => "generic",
            Self::Group => "group",
            Self::Heading => "heading",
            Self::Img => "img",
            Self::List => "list",
            Self::ListItem => "list-item",
            Self::Main => "main",
            Self::Math => "math",
            Self::Navigation => "navigation",
            Self::Note => "note",
            Self::Presentation => "presentation",
            Self::Region => "region",
            Self::Separator => "separator",
            Self::Toolbar => "toolbar",
            Self::Alert => "alert",
            Self::AlertDialog => "alert-dialog",
            Self::Button => "button",
            Self::Cell => "cell",
            Self::CheckBox => "check-box",
            Self::ColumnHeader => "column-header",
            Self::ComboBox => "combo-box",
            Self::Dialog => "dialog",
            Self::Grid => "grid",
            Self::GridCell => "grid-cell",
            Self::Link => "link",
            Self::ListBox => "list-box",
            Self::Log => "log",
            Self::Marquee => "marquee",
            Self::Menu => "menu",
            Self::MenuBar => "menu-bar",
            Self::MenuItem => "menu-item",
            Self::MenuItemCheckBox => "menu-item-check-box",
            Self::MenuItemRadio => "menu-item-radio",
            Self::Option => "option",
            Self::ProgressBar => "progress-bar",
            Self::Radio => "radio",
            Self::RadioGroup => "radio-group",
            Self::Row => "row",
            Self::RowGroup => "row-group",
            Self::RowHeader => "row-header",
            Self::ScrollBar => "scroll-bar",
            Self::Search => "search",
            Self::SearchBox => "search-box",
            Self::Slider => "slider",
            Self::SpinButton => "spin-button",
            Self::Status => "status",
            Self::Switch => "switch",
            Self::Tab => "tab",
            Self::Table => "table",
            Self::TabList => "tab-list",
            Self::TabPanel => "tab-panel",
            Self::TextBox => "text-box",
            Self::Timer => "timer",
            Self::Tree => "tree",
            Self::TreeGrid => "tree-grid",
            Self::TreeItem => "tree-item",
            Self::Unknown(s) => s.as_str(),
        }
    }

    pub(crate) fn from_str_role(s: &str) -> Self {
        match s {
            "application" => Self::Application,
            "article" => Self::Article,
            "banner" => Self::Banner,
            "blockquote" => Self::Blockquote,
            "complementary" => Self::Complementary,
            "content-info" => Self::ContentInfo,
            "definition" => Self::Definition,
            "directory" => Self::Directory,
            "document" | "RootWebArea" | "rootWebArea" => Self::Document,
            "feed" => Self::Feed,
            "figure" => Self::Figure,
            "form" => Self::Form,
            "generic" => Self::Generic,
            "group" => Self::Group,
            "heading" => Self::Heading,
            "img" => Self::Img,
            "list" => Self::List,
            "list-item" => Self::ListItem,
            "main" => Self::Main,
            "math" => Self::Math,
            "navigation" => Self::Navigation,
            "note" => Self::Note,
            "presentation" => Self::Presentation,
            "region" => Self::Region,
            "separator" => Self::Separator,
            "toolbar" => Self::Toolbar,
            "alert" => Self::Alert,
            "alert-dialog" => Self::AlertDialog,
            "button" => Self::Button,
            "cell" => Self::Cell,
            "check-box" => Self::CheckBox,
            "column-header" => Self::ColumnHeader,
            "combo-box" => Self::ComboBox,
            "dialog" => Self::Dialog,
            "grid" => Self::Grid,
            "grid-cell" => Self::GridCell,
            "link" => Self::Link,
            "list-box" => Self::ListBox,
            "log" => Self::Log,
            "marquee" => Self::Marquee,
            "menu" => Self::Menu,
            "menu-bar" => Self::MenuBar,
            "menu-item" => Self::MenuItem,
            "menu-item-check-box" => Self::MenuItemCheckBox,
            "menu-item-radio" => Self::MenuItemRadio,
            "option" => Self::Option,
            "progress-bar" => Self::ProgressBar,
            "radio" => Self::Radio,
            "radio-group" => Self::RadioGroup,
            "row" => Self::Row,
            "row-group" => Self::RowGroup,
            "row-header" => Self::RowHeader,
            "scroll-bar" => Self::ScrollBar,
            "search" => Self::Search,
            "search-box" => Self::SearchBox,
            "slider" => Self::Slider,
            "spin-button" => Self::SpinButton,
            "status" => Self::Status,
            "switch" => Self::Switch,
            "tab" => Self::Tab,
            "table" => Self::Table,
            "tab-list" => Self::TabList,
            "tab-panel" => Self::TabPanel,
            "text-box" => Self::TextBox,
            "timer" => Self::Timer,
            "tree" => Self::Tree,
            "tree-grid" => Self::TreeGrid,
            "tree-item" => Self::TreeItem,
            // Chrome internal role names not in WAI-ARIA
            "StaticText" | "InlineTextBox" | "LineBreak" => Self::Generic,
            _ => Self::Unknown(s.to_string()),
        }
    }

    pub fn is_landmark(&self) -> bool {
        matches!(
            self,
            AriaRole::Banner
                | AriaRole::Complementary
                | AriaRole::ContentInfo
                | AriaRole::Form
                | AriaRole::Main
                | AriaRole::Navigation
                | AriaRole::Region
                | AriaRole::Search
        )
    }

    pub fn is_widget(&self) -> bool {
        matches!(
            self,
            AriaRole::Alert
                | AriaRole::AlertDialog
                | AriaRole::Button
                | AriaRole::CheckBox
                | AriaRole::ComboBox
                | AriaRole::Dialog
                | AriaRole::Grid
                | AriaRole::Link
                | AriaRole::ListBox
                | AriaRole::Menu
                | AriaRole::MenuBar
                | AriaRole::MenuItem
                | AriaRole::MenuItemCheckBox
                | AriaRole::MenuItemRadio
                | AriaRole::Option
                | AriaRole::ProgressBar
                | AriaRole::Radio
                | AriaRole::RadioGroup
                | AriaRole::ScrollBar
                | AriaRole::SearchBox
                | AriaRole::Slider
                | AriaRole::SpinButton
                | AriaRole::Switch
                | AriaRole::Tab
                | AriaRole::TabList
                | AriaRole::TabPanel
                | AriaRole::TextBox
                | AriaRole::Tree
                | AriaRole::TreeGrid
                | AriaRole::TreeItem
        )
    }
}

impl std::fmt::Display for AriaRole {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

impl serde::Serialize for AriaRole {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}

impl<'de> serde::Deserialize<'de> for AriaRole {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        struct V;
        impl<'de> serde::de::Visitor<'de> for V {
            type Value = AriaRole;
            fn expecting(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
                f.write_str("an ARIA role string")
            }
            fn visit_str<E: serde::de::Error>(self, s: &str) -> std::result::Result<AriaRole, E> {
                Ok(AriaRole::from_str_role(s))
            }
        }
        d.deserialize_str(V)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn known_role_serde() {
        let role = AriaRole::Button;
        let json = serde_json::to_string(&role).unwrap();
        assert_eq!(json, "\"button\"");
        let back: AriaRole = serde_json::from_str(&json).unwrap();
        assert_eq!(back, AriaRole::Button);
    }

    #[test]
    fn unknown_role_serde() {
        let json = "\"custom-widget\"";
        let role: AriaRole = serde_json::from_str(json).unwrap();
        assert_eq!(role, AriaRole::Unknown("custom-widget".into()));
    }

    #[test]
    fn landmark_check() {
        assert!(AriaRole::Banner.is_landmark());
        assert!(AriaRole::Main.is_landmark());
        assert!(!AriaRole::Button.is_landmark());
    }

    #[test]
    fn widget_check() {
        assert!(AriaRole::Button.is_widget());
        assert!(AriaRole::TextBox.is_widget());
        assert!(!AriaRole::Main.is_widget());
    }

    #[test]
    fn display_known() {
        assert_eq!(AriaRole::Button.to_string(), "button");
        assert_eq!(AriaRole::MenuItemCheckBox.to_string(), "menu-item-check-box");
    }

    #[test]
    fn display_unknown() {
        assert_eq!(AriaRole::Unknown("my-role".into()).to_string(), "my-role");
    }
}
