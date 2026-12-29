use percent_encoding::{utf8_percent_encode, AsciiSet, CONTROLS};
use reqwest::Client;
use serde::{Deserialize, Serialize};
use std::time::Duration;

use crate::DEFAULT_ANYDOOR_BASE_URL;

const PATH_SEG_ENCODE: &AsciiSet = &CONTROLS
    .add(b' ')
    .add(b'"')
    .add(b'#')
    .add(b'%')
    .add(b'<')
    .add(b'>')
    .add(b'?')
    .add(b'`')
    .add(b'{')
    .add(b'}')
    .add(b'\\')
    .add(b'^')
    .add(b'|');

fn default_col_span() -> u8 {
    2
}

fn default_row_span() -> u8 {
    1
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct AnydoorShortcut {
    pub name: String,
    pub to: String,
    pub icon: String,
    pub color: String,
    #[serde(rename = "colSpan")]
    pub col_span: u8,
    #[serde(rename = "rowSpan")]
    pub row_span: u8,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct SubjectTool {
    pub name: String,
    pub desc: String,
    pub to: String,
    pub icon: String,
    pub color: String,
    #[serde(rename = "colSpan")]
    pub col_span: u8,
    #[serde(rename = "rowSpan")]
    pub row_span: u8,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct CountdownInfo {
    pub title: String,
    #[serde(rename = "dateLabel")]
    pub date_label: String,
    pub date: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct AnydoorNavReply {
    pub ok: bool,
    pub live: bool,
    pub items: Vec<AnydoorShortcut>,
}

#[derive(Debug, Deserialize)]
struct RawNavItem {
    name: String,
    url: String,
    #[serde(default)]
    icon: String,
    #[serde(default)]
    color: String,
    #[serde(default = "default_col_span")]
    c: u8,
    #[serde(default = "default_row_span")]
    r: u8,
}

pub fn default_countdown() -> CountdownInfo {
    CountdownInfo {
        title: "离2027届首考还有".to_string(),
        date_label: "2027年1月6日".to_string(),
        date: "2027-01-06".to_string(),
    }
}

pub fn map_anydoor_icon(icon: &str) -> &'static str {
    match icon.trim().to_ascii_lowercase().as_str() {
        "library" => "mdi-school-outline",
        "folder" => "mdi-cloud-outline",
        "camera" => "mdi-image",
        "play" => "mdi-video",
        "calendar" => "mdi-cloud-upload-outline",
        "mail" => "mdi-email-outline",
        "heart" => "mdi-cards-heart-outline",
        "gift" => "mdi-dice-multiple-outline",
        "star" => "mdi-star-outline",
        "building" => "mdi-magnify",
        "users" => "mdi-seat-outline",
        "alarm" => "mdi-timer-sand",
        "map" => "mdi-clipboard-text-outline",
        "images" => "mdi-wrench-outline",
        "book" => "mdi-calendar-clock",
        "video" => "mdi-television-classic",
        "clock" => "mdi-clock-outline",
        "card" => "mdi-music-note-outline",
        "pen" => "mdi-book-open-page-variant-outline",
        "math" => "mdi-function-variant",
        "yuwen" => "mdi-book-open-variant",
        "english" => "mdi-translate",
        "physics" => "mdi-atom",
        "chem" => "mdi-flask-outline",
        "bio" => "mdi-dna",
        "politics" => "mdi-scale-balance",
        "history" => "mdi-bank-outline",
        "geo" => "mdi-earth",
        "brain" => "mdi-brain",
        _ => "mdi-open-in-new",
    }
}

pub fn resolve_anydoor_url(base_url: &str, raw_url: &str) -> String {
    let trimmed = raw_url.trim();
    if trimmed.starts_with("http://")
        || trimmed.starts_with("https://")
        || trimmed.starts_with("rtmp://")
    {
        return trimmed.to_string();
    }
    let base = base_url.trim_end_matches('/');
    let rel = trimmed
        .strip_prefix("./")
        .unwrap_or(trimmed)
        .trim_start_matches('/');
    let encoded = rel
        .split('/')
        .map(|seg| utf8_percent_encode(seg, PATH_SEG_ENCODE).to_string())
        .collect::<Vec<_>>()
        .join("/");
    format!("{base}/{encoded}")
}

fn s(name: &str, to: &str, icon: &str, color: &str, col_span: u8, row_span: u8) -> AnydoorShortcut {
    AnydoorShortcut {
        name: name.to_string(),
        to: to.to_string(),
        icon: icon.to_string(),
        color: color.to_string(),
        col_span,
        row_span,
    }
}

fn t(
    name: &str,
    desc: &str,
    to: &str,
    icon: &str,
    color: &str,
    col_span: u8,
    row_span: u8,
) -> SubjectTool {
    SubjectTool {
        name: name.to_string(),
        desc: desc.to_string(),
        to: to.to_string(),
        icon: icon.to_string(),
        color: color.to_string(),
        col_span,
        row_span,
    }
}

/// Built-in 19 official Chunhui Anydoor homepage shortcuts (40 cells = exact 4×10 grid).
pub fn default_anydoor_shortcuts() -> Vec<AnydoorShortcut> {
    vec![
        s("校园网", "http://10.181.200.3/home/home4pc/", "mdi-school-outline", "#471100", 2, 2),
        s("云上春晖（网页）", "http://10.181.201.188:5000/", "mdi-cloud-outline", "#087bee", 2, 1),
        s("春晖图库", "http://10.181.201.188/photo/", "mdi-image", "#e9b455", 2, 1),
        s("春晖视频", "http://10.181.201.185:82/", "mdi-video", "#e8756a", 2, 1),
        s("素材上传通道", "http://10.181.201.182:3002/", "mdi-cloud-upload-outline", "#9d8ce6", 2, 1),
        s("互动云笺", "http://10.181.201.182:3003/", "mdi-email-outline", "#4fb3a9", 2, 1),
        s("真心话大冒险", "http://10.181.201.182:3008/Truth%20or%20Dare.html", "mdi-cards-heart-outline", "#e08bb0", 2, 1),
        s("学号抽奖", "http://10.181.201.182:3008/Student%20ID%20Raffle.html", "mdi-dice-multiple-outline", "#a7c05a", 2, 1),
        s("评分系统", "http://10.181.201.182:3001/", "mdi-star-outline", "#6fbf8f", 2, 1),
        s("失物招领", "http://10.181.200.3/lostAndFound/lostAndFoundList/", "mdi-magnify", "#ffa0dc", 2, 1),
        s("班级排座", "http://10.181.201.182:3012/", "mdi-seat-outline", "#13a9e0", 2, 1),
        s("倒计时", "http://10.181.201.182:3008/Countdown.html", "mdi-timer-sand", "#736755", 2, 1),
        s("作业提交与批阅", "http://10.181.201.182:3010/", "mdi-clipboard-text-outline", "#c28ce6", 2, 1),
        s("报修系统", "http://10.181.201.182:3011/", "mdi-wrench-outline", "#38616e", 2, 1),
        s("课表查询", "http://10.181.200.3/subjectArrangement/ClassClassArrangement_JustForView/", "mdi-calendar-clock", "#8083a9", 2, 1),
        s("春晖直播", "http://10.181.201.182:3008/%E6%98%A5%E6%99%96%E7%9B%B4%E6%92%AD.html", "mdi-television-classic", "#1d2500", 2, 1),
        s("全屏时钟", "http://10.181.201.182:3008/%E6%97%B6%E9%92%9F.html", "mdi-clock-outline", "#a52949", 2, 1),
        s("春晖之声投稿/点歌", "http://10.181.203.65:3002/", "mdi-music-note-outline", "#e98f55", 2, 1),
        s("学科工具", "http://10.181.201.182:3008/%E5%B0%8F%E9%97%A8%E6%88%B7/xueke.html", "mdi-book-open-page-variant-outline", "#1266bb", 2, 1),
    ]
}

/// Built-in 15 Chunhui Anydoor subject tool entries ordered for a gap-free 4×10 grid (40 cells).
pub fn default_subject_tools() -> Vec<SubjectTool> {
    vec![
        t("（数）GeoGebra", "动态几何与函数绘图", "http://10.181.201.182:3015/", "mdi-function-variant", "#52bf8f", 2, 2),
        t("（数）数学 学科工具", "数学教学交互工具集", "http://10.181.201.182:3008/%E5%B0%8F%E9%97%A8%E6%88%B7/%E5%AD%A6%E7%A7%91%E5%B7%A5%E5%85%B7/%E6%95%B0%E5%AD%A6/index.html", "mdi-function-variant", "#52bf8f", 2, 2),
        t("（语）语文 学科工具", "语文教学与阅读工具", "http://10.181.201.182:3008/%E5%B0%8F%E9%97%A8%E6%88%B7/%E5%AD%A6%E7%A7%91%E5%B7%A5%E5%85%B7/%E8%AF%AD%E6%96%87/index.html", "mdi-book-open-variant", "#e9b455", 2, 2),
        t("（英）英语学科工具", "英语听说读写辅助工具", "http://10.181.201.182:3008/%E5%B0%8F%E9%97%A8%E6%88%B7/%E5%AD%A6%E7%A7%91%E5%B7%A5%E5%85%B7/%E8%8B%B1%E8%AF%AD/index.html", "mdi-translate", "#df67e6", 2, 1),
        t("2008-2026 高考真题检索（仅内部使用）", "历年高考真题查询库", "http://10.181.201.182:3018/", "mdi-file-document-edit-outline", "#7900ff", 2, 2),
        t("（英）英语词典", "内网离线英语词典", "http://10.181.201.182:8000/", "mdi-translate", "#df67e6", 2, 1),
        t("（物）物理虚拟实验室", "PhET 与物理实验课件", "http://10.181.201.182:3008/%E5%B0%8F%E9%97%A8%E6%88%B7/%E5%AD%A6%E7%A7%91%E5%B7%A5%E5%85%B7/%E7%89%A9%E7%90%86/index.html", "mdi-atom", "#195e8c", 3, 1),
        t("（化）铜匠实验室", "化学 3D 虚拟实验课件", "http://10.181.201.182:3008/%E5%B0%8F%E9%97%A8%E6%88%B7/%E5%AD%A6%E7%A7%91%E5%B7%A5%E5%85%B7/%E9%93%9C%E5%8C%A0%E5%AE%9E%E9%AA%8C%E5%AE%A4/index.html", "mdi-flask-outline", "#07a9e0", 3, 1),
        t("（化）化学活页课本", "交互式化学活页课本", "http://10.181.201.182:3008/%E5%B0%8F%E9%97%A8%E6%88%B7/%E5%AD%A6%E7%A7%91%E5%B7%A5%E5%85%B7/%E5%8C%96%E5%AD%A6/%E5%8C%96%E5%AD%A6%E6%B4%BB%E9%A1%B5%E8%AF%BE%E6%9C%AC.html", "mdi-flask-outline", "#07a9e0", 2, 1),
        t("（生）生物虚拟实验室", "生物实验与模拟仿真", "http://10.181.201.182:3008/%E5%B0%8F%E9%97%A8%E6%88%B7/%E5%AD%A6%E7%A7%91%E5%B7%A5%E5%85%B7/%E7%94%9F%E7%89%A9/index.html", "mdi-dna", "#143292", 2, 1),
        t("（政）政治学科工具", "政治学科教学工具集", "http://10.181.201.182:3008/%E5%B0%8F%E9%97%A8%E6%88%B7/%E5%AD%A6%E7%A7%91%E5%B7%A5%E5%85%B7/%E6%94%BF%E6%B2%BB/index.html", "mdi-scale-balance", "#9c0000", 2, 1),
        t("（历）历史学科工具", "历史学科教学工具集", "http://10.181.201.182:3008/%E5%B0%8F%E9%97%A8%E6%88%B7/%E5%AD%A6%E7%A7%91%E5%B7%A5%E5%85%B7/%E5%8E%86%E5%8F%B2/%E5%8E%86%E5%8F%B2/index.html", "mdi-bank-outline", "#e8756a", 2, 1),
        t("（史）华夏朝代四层联动查询", "朝代年表与联动检索", "http://10.181.201.182:3008/%E5%B0%8F%E9%97%A8%E6%88%B7/%E5%AD%A6%E7%A7%91%E5%B7%A5%E5%85%B7/%E5%8E%86%E5%8F%B2/%E5%8D%8E%E5%A4%8F%E6%9C%9D%E4%BB%A3%E5%9B%9B%E5%B1%82%E8%81%94%E5%8A%A8%E6%9F%A5%E8%AF%A2.html", "mdi-bank-outline", "#e8756a", 2, 1),
        t("（地）地理虚拟实验室", "地理实验与模拟演示", "http://10.181.201.182:3008/%E5%B0%8F%E9%97%A8%E6%88%B7/%E5%AD%A6%E7%A7%91%E5%B7%A5%E5%85%B7/%E5%9C%B0%E7%90%86/index.html", "mdi-earth", "#2e2a61", 2, 1),
        t("（地）地理活页课本", "交互式地理活页课本", "http://10.181.201.182:3008/%E5%B0%8F%E9%97%A8%E6%88%B7/%E5%AD%A6%E7%A7%91%E5%B7%A5%E5%85%B7/%E5%9C%B0%E7%90%86/%E5%9C%B0%E7%90%86%E6%B4%BB%E9%A1%B5%E8%AF%BE%E6%9C%AC.html", "mdi-earth", "#2e2a61", 2, 1),
    ]
}

fn build_anydoor_client() -> Result<Client, reqwest::Error> {
    Client::builder()
        .no_proxy()
        .timeout(Duration::from_millis(2500))
        .build()
}

/// Fetches live shortcuts from `{base_url}/api/nav` (bypassing system proxy).
/// Returns `(true, items)` on success, or `(false, default_anydoor_shortcuts())` on failure/empty.
pub async fn fetch_live_anydoor_shortcuts(base_url: &str) -> (bool, Vec<AnydoorShortcut>) {
    let base = if base_url.trim().is_empty() {
        DEFAULT_ANYDOOR_BASE_URL
    } else {
        base_url.trim().trim_end_matches('/')
    };
    let client = match build_anydoor_client() {
        Ok(c) => c,
        Err(_) => return (false, default_anydoor_shortcuts()),
    };

    let url = format!("{base}/api/nav");
    let raw_items: Vec<RawNavItem> = match client.get(&url).send().await {
        Ok(resp) if resp.status().is_success() => match resp.json().await {
            Ok(list) => list,
            Err(_) => return (false, default_anydoor_shortcuts()),
        },
        _ => return (false, default_anydoor_shortcuts()),
    };

    if raw_items.is_empty() {
        return (false, default_anydoor_shortcuts());
    }

    let items: Vec<AnydoorShortcut> = raw_items
        .into_iter()
        .map(|it| {
            let color = if it.color.trim().is_empty() {
                "#1976d2".to_string()
            } else {
                it.color
            };
            AnydoorShortcut {
                name: it.name,
                to: resolve_anydoor_url(base, &it.url),
                icon: map_anydoor_icon(&it.icon).to_string(),
                color,
                col_span: it.c.clamp(1, 10),
                row_span: it.r.clamp(1, 4),
            }
        })
        .collect();

    (true, items)
}

/// Fetches live exam countdown info from `{base_url}/api/countdown` (bypassing system proxy).
/// Returns `(true, info)` on success, or `(false, default_countdown())` on failure/empty.
pub async fn fetch_live_countdown(base_url: &str) -> (bool, CountdownInfo) {
    let base = if base_url.trim().is_empty() {
        DEFAULT_ANYDOOR_BASE_URL
    } else {
        base_url.trim().trim_end_matches('/')
    };
    let client = match build_anydoor_client() {
        Ok(c) => c,
        Err(_) => return (false, default_countdown()),
    };

    let url = format!("{base}/api/countdown");
    match client.get(&url).send().await {
        Ok(resp) if resp.status().is_success() => match resp.json::<CountdownInfo>().await {
            Ok(info) if !info.title.trim().is_empty() && !info.date.trim().is_empty() => {
                (true, info)
            }
            _ => (false, default_countdown()),
        },
        _ => (false, default_countdown()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::routing::get;
    use axum::Router;

    #[test]
    fn default_lists_have_expected_counts_spans_and_urls() {
        let nav = default_anydoor_shortcuts();
        assert_eq!(nav.len(), 19);
        let nav_cells: usize = nav
            .iter()
            .map(|x| x.col_span as usize * x.row_span as usize)
            .sum();
        assert_eq!(nav_cells, 40);
        assert!(nav.iter().any(|x| x.name == "校园网"
            && x.to == "http://10.181.200.3/home/home4pc/"
            && x.col_span == 2
            && x.row_span == 2));
        assert!(nav.iter().any(|x| x.name == "学科工具" && x.to.ends_with("/xueke.html")));

        let subjects = default_subject_tools();
        assert_eq!(subjects.len(), 15);
        let subject_cells: usize = subjects
            .iter()
            .map(|x| x.col_span as usize * x.row_span as usize)
            .sum();
        assert_eq!(subject_cells, 40);
        assert!(subjects
            .iter()
            .any(|x| x.name.contains("GeoGebra") && x.to == "http://10.181.201.182:3015/"));
        assert!(subjects
            .iter()
            .any(|x| x.name.contains("高考真题检索") && x.to == "http://10.181.201.182:3018/"));
    }

    #[test]
    fn resolves_and_encodes_relative_anydoor_urls() {
        assert_eq!(
            resolve_anydoor_url("http://10.181.201.182:3008", "./Countdown.html"),
            "http://10.181.201.182:3008/Countdown.html"
        );
        assert_eq!(
            resolve_anydoor_url("http://10.181.201.182:3008", "./春晖直播.html"),
            "http://10.181.201.182:3008/%E6%98%A5%E6%99%96%E7%9B%B4%E6%92%AD.html"
        );
        assert_eq!(
            resolve_anydoor_url("http://10.181.201.182:3008/", "./小门户/xueke.html"),
            "http://10.181.201.182:3008/%E5%B0%8F%E9%97%A8%E6%88%B7/xueke.html"
        );
        assert_eq!(
            resolve_anydoor_url("http://10.181.201.182:3008", "http://10.181.200.3/home/home4pc/"),
            "http://10.181.200.3/home/home4pc/"
        );
    }

    #[tokio::test]
    async fn fetches_live_nav_and_falls_back_when_unreachable() {
        let app = Router::new().route(
            "/api/nav",
            get(|| async {
                r##"[
                    {"name":"校园网","url":"http://10.181.200.3/home/home4pc/","icon":"library","color":"#471100","c":2,"r":2},
                    {"name":"春晖直播","url":"./春晖直播.html","icon":"video","color":"#1d2500"},
                    {"name":"学科工具","url":"./小门户/xueke.html","icon":"pen","color":"#1266bb","c":3,"r":1}
                ]"##
            }),
        );
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        let srv = tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });

        let (live, items) = fetch_live_anydoor_shortcuts(&format!("http://{addr}")).await;
        assert!(live);
        assert_eq!(items.len(), 3);
        assert_eq!(items[0].col_span, 2);
        assert_eq!(items[0].row_span, 2);
        assert_eq!(items[1].col_span, 2);
        assert_eq!(items[1].row_span, 1);
        assert_eq!(
            items[1].to,
            format!("http://{addr}/%E6%98%A5%E6%99%96%E7%9B%B4%E6%92%AD.html")
        );
        assert_eq!(items[2].col_span, 3);
        assert_eq!(items[2].row_span, 1);
        assert_eq!(
            items[2].to,
            format!("http://{addr}/%E5%B0%8F%E9%97%A8%E6%88%B7/xueke.html")
        );

        srv.abort();

        let (live_off, fallback) = fetch_live_anydoor_shortcuts(&format!("http://{addr}")).await;
        assert!(!live_off);
        assert_eq!(fallback.len(), 19);
    }

    #[tokio::test]
    async fn fetches_live_countdown_and_falls_back_when_unreachable() {
        let app = Router::new().route(
            "/api/countdown",
            get(|| async {
                r#"{"title":"离2027届高考还有","dateLabel":"2027年6月7日","date":"2027-06-07"}"#
            }),
        );
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        let srv = tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });

        let (live, info) = fetch_live_countdown(&format!("http://{addr}")).await;
        assert!(live);
        assert_eq!(info.title, "离2027届高考还有");
        assert_eq!(info.date_label, "2027年6月7日");
        assert_eq!(info.date, "2027-06-07");

        srv.abort();

        let (live_off, fallback) = fetch_live_countdown(&format!("http://{addr}")).await;
        assert!(!live_off);
        assert_eq!(fallback, default_countdown());
    }
}
