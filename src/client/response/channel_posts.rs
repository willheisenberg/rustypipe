//! Posts on the "Posts" (formerly "Community") tab of a channel

use serde::Deserialize;
use serde_with::{serde_as, DefaultOnError, VecSkipError};

use crate::serializer::{
    text::{Text, TextComponents},
    MapResult,
};

use super::{
    video_item::VideoRenderer, ContinuationActionWrap, ContinuationItemRenderer, Thumbnails,
};

/// Response of the posts tab and of its continuations
#[serde_as]
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ChannelPosts {
    pub contents: Option<Contents>,
    #[serde(default, alias = "onResponseReceivedActions")]
    #[serde_as(as = "VecSkipError<_>")]
    pub on_response_received_endpoints: Vec<ContinuationActionWrap<PostListItem>>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Contents {
    pub two_column_browse_results_renderer: TwoColumn,
}

#[serde_as]
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct TwoColumn {
    #[serde_as(as = "VecSkipError<_>")]
    pub tabs: Vec<TabWrap>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct TabWrap {
    pub tab_renderer: Tab,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Tab {
    #[serde(default)]
    pub selected: bool,
    pub content: Option<SectionListWrap>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct SectionListWrap {
    pub section_list_renderer: SectionList,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct SectionList {
    pub contents: MapResult<Vec<ItemSectionWrap>>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ItemSectionWrap {
    pub item_section_renderer: ItemSection,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ItemSection {
    pub contents: MapResult<Vec<PostListItem>>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) enum PostListItem {
    BackstagePostThreadRenderer {
        post: PostWrap,
    },
    #[serde(alias = "continuationItemViewModel")]
    ContinuationItemRenderer(ContinuationItemRenderer),
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct PostWrap {
    pub backstage_post_renderer: BackstagePost,
}

#[serde_as]
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct BackstagePost {
    pub post_id: String,
    pub content_text: Option<TextComponents>,
    /// Textual publish date (e.g. `2 days ago`)
    #[serde_as(as = "Text")]
    pub published_time_text: String,
    /// Number of likes
    #[serde_as(as = "Option<Text>")]
    pub vote_count: Option<String>,
    #[serde(default)]
    #[serde_as(as = "DefaultOnError")]
    pub backstage_attachment: Option<Attachment>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) enum Attachment {
    BackstageImageRenderer(Image),
    PostMultiImageRenderer { images: Vec<ImageWrap> },
    VideoRenderer(VideoRenderer),
    PollRenderer(Poll),
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ImageWrap {
    pub backstage_image_renderer: Image,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Image {
    pub image: Thumbnails,
}

#[serde_as]
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Poll {
    pub choices: Vec<PollChoice>,
    /// Number of votes (e.g. `195,785 votes`)
    #[serde_as(as = "Option<Text>")]
    pub total_votes: Option<String>,
}

#[serde_as]
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct PollChoice {
    #[serde_as(as = "Text")]
    pub text: String,
}
