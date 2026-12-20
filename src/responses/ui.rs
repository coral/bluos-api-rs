use super::*;

model!(UiConfiguration, "configuration", {}, |e| {
    routes: Vec<UiRoute> = e.items("item").cloned().map(UiRoute::from_element).collect::<Result<_>>()?,
});
model!(UiRoute, "item", {
    id: String = "id",
    uri: String = "URI",
    result_type: String = "resultType",
});
model!(UiQueue, "queue", {
    id: String = "id",
    offset: u64 = "offset",
    total: u64 = "total",
}, |e| {
    modified: Option<bool> = e.flag("modified")?,
    entries: Vec<UiNode> = e.items("item").map(UiNode::read).collect::<Result<_>>()?,
    buttons: Vec<UiNode> = e.items("button").map(UiNode::read).collect::<Result<_>>()?,
});
model!(ContextMenu, "contextMenu", {
    title: String = "title",
    subtitle: String = "subTitle",
    image: String = "image",
    version: String = "version",
}, |e| {
    entries: Vec<UiNode> = e.items("item").map(UiNode::read).collect::<Result<_>>()?,
});

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum UiKind {
    NowPlayingMatch,
    RefreshOnStatusChange,
    Row,
    List,
    Item,
    Button,
    Input,
    Service,
    Source,
    SmallThumbnail,
    LargeThumbnail,
    Teaser,
    SelectorMenu,
    MenuAction,
    Search,
    Footer,
    Other(String),
}
impl From<&str> for UiKind {
    fn from(tag: &str) -> Self {
        match tag {
            "nowPlayingMatch" => Self::NowPlayingMatch,
            "refreshOnStatusChange" => Self::RefreshOnStatusChange,
            "row" => Self::Row,
            "list" => Self::List,
            "item" => Self::Item,
            "button" => Self::Button,
            "input" => Self::Input,
            "service" => Self::Service,
            "source" => Self::Source,
            "smallThumbnail" => Self::SmallThumbnail,
            "largeThumbnail" => Self::LargeThumbnail,
            "teaser" => Self::Teaser,
            "selectorMenu" => Self::SelectorMenu,
            "menuAction" => Self::MenuAction,
            "search" => Self::Search,
            "footer" => Self::Footer,
            other => Self::Other(other.to_owned()),
        }
    }
}
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct UiAction {
    pub kind: Option<String>,
    pub uri: Option<String>,
    pub result_type: Option<String>,
    pub title: Option<String>,
    pub service: Option<String>,
    pub notification: Option<String>,
    pub notification_icon: Option<String>,
    pub refresh_screen: Option<bool>,
    pub haptic: Option<bool>,
    pub close_screen: Option<bool>,
}
impl UiAction {
    fn read(e: &Element) -> Result<Self> {
        Ok(Self {
            kind: e.value("type")?,
            uri: e.value("URI")?,
            result_type: e.value("resultType")?,
            title: e.value("title")?,
            service: e.value("service")?,
            notification: e.value("notification")?,
            notification_icon: e.value("notificationIcon")?,
            refresh_screen: e.flag("refreshScreen")?,
            haptic: e.flag("haptic")?,
            close_screen: e.flag("closeScreen")?,
        })
    }
    pub fn request(&self) -> Result<Request<Reply>> {
        self.uri
            .as_deref()
            .map(Request::get)
            .ok_or(Error::Unsupported)
    }
}
/// A screen component. Sibling order and unknown component names are preserved.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct UiNode {
    pub kind: UiKind,
    pub id: Option<String>,
    pub key: Option<String>,
    pub value: Option<String>,
    pub title: Option<String>,
    pub subtitle: Option<String>,
    pub sub_subtitle: Option<String>,
    pub text: Option<String>,
    pub image: Option<String>,
    pub icon: Option<String>,
    pub service: Option<String>,
    pub object_type: Option<String>,
    pub duration: Option<String>,
    pub quality: Option<Quality>,
    pub selected: Option<bool>,
    pub prompt: Option<String>,
    pub parameter_name: Option<String>,
    pub action: Option<UiAction>,
    pub play_action: Option<UiAction>,
    pub context_menu: Option<UiAction>,
    pub children: Vec<UiNode>,
}
impl UiNode {
    fn read(e: &Element) -> Result<Self> {
        Ok(Self {
            kind: e.name.as_str().into(),
            id: e.value("id")?,
            key: e.value("key")?,
            value: e.value("value")?,
            title: e.value("title")?,
            subtitle: e.value("subTitle")?,
            sub_subtitle: e.value("subSubTitle")?,
            text: e.value("text")?,
            image: e.value("image")?,
            icon: e.value("icon")?,
            service: e.value("service")?,
            object_type: e.value("objectType")?,
            duration: e.value("duration")?,
            quality: e.value("quality")?,
            selected: e.flag("selected")?,
            prompt: e.value("prompt")?,
            parameter_name: e.value("parameterName")?,
            action: e
                .child("action")
                .or_else(|| e.attributes.contains_key("URI").then_some(e))
                .map(UiAction::read)
                .transpose()?,
            play_action: e.child("playAction").map(UiAction::read).transpose()?,
            context_menu: e.child("contextMenu").map(UiAction::read).transpose()?,
            children: nodes(e)?,
        })
    }
}
pub(super) fn nodes(e: &Element) -> Result<Vec<UiNode>> {
    e.children
        .iter()
        .filter(|x| !matches!(x.name.as_str(), "action" | "playAction" | "contextMenu"))
        .map(UiNode::read)
        .collect()
}
