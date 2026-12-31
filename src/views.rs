//! Maud escapes all text and attributes from the mock dataset.
use crate::{Checks, Data, Status, capacity_label};
use maud::{Markup, html};

pub(crate) const STORAGE_AVAILABLE: &str =
    "Tiến độ được lưu trên trình duyệt của bạn (localStorage).";

const CITIES: [(&str, u16, u16); 8] = [
    ("Hoài Nhơn", 315, 155),
    ("Phù Cát", 300, 250),
    ("Quy Nhơn", 325, 405),
    ("Tuy Phước", 250, 420),
    ("An Nhơn", 200, 385),
    ("An Lão", 210, 100),
    ("Vĩnh Thạnh", 110, 160),
    ("Tây Sơn", 140, 300),
];

pub fn map(data: &Data, active: &str) -> Markup {
    html! {
        rect x="0" y="0" width="800" height="520" fill="#0c2437" {}
        path d="M0,0 L360,0 L345,60 L350,120 L330,160 L345,210 L330,260 L355,320 L340,360 L350,420 L320,470 L330,520 L0,520 Z"
             fill="#16324a" stroke="#2c5a7c" stroke-width="2" {}
        text x="60" y="40" fill="#7fb3d5" font-size="15" font-weight="700" { "TỈNH BÌNH ĐỊNH" }
        text x="600" y="40" fill="#5d89a8" font-size="15" font-style="italic" { "BIỂN ĐÔNG" }
        path d="M60,330 Q160,360 210,390 T340,430" fill="none" stroke="#3d7ea6" stroke-width="3" opacity="0.7" {}
        text x="90" y="352" fill="#5d99c2" font-size="11" { "Sông Kôn" }
        @for (name,x,y) in CITIES {
            g {
                circle cx=(x) cy=(y) r="4" fill="#9fc9e8" {}
                text x=(x-8) y=(y-9) fill="#c9e3f5" font-size="12" text-anchor="end" { (name) }
            }
        }
        @for s in data.storms.iter().filter(|s| active == "all" || s.id == active) {
            g {
                polyline points=(s.polyline(false)) fill="none" stroke=(s.color) stroke-width="3" {}
                polyline points=(s.polyline(true)) fill="none" stroke=(s.color) stroke-width="3" stroke-dasharray="8 6" opacity="0.85" {}
                @for (i,p) in s.track.iter().enumerate() {
                    @let current = p.status == Status::Current;
                    @let label = format!("{} · {} · gió {} km/h",s.name,p.t,p.wind);
                    g data-storm=(s.id) data-index=(i) tabindex="0" role="button" aria-label=(label) {
                        circle cx=(p.x) cy=(p.y) r=(if current {11} else {6})
                            fill=(if p.status == Status::Forecast { "transparent" } else { &s.color })
                            stroke=(s.color) stroke-width="2" {}
                        @if current {
                            circle.pulse cx=(p.x) cy=(p.y) r="18" fill="none" stroke=(s.color) stroke-width="1.5" opacity="0.6" {
                                animate attributeName="r" values="14;24;14" dur="2s" repeatCount="indefinite" {}
                                animate attributeName="opacity" values="0.7;0.1;0.7" dur="2s" repeatCount="indefinite" {}
                            }
                        }
                        title { (label) }
                    }
                }
            }
        }
        g font-size="12" fill="#c9e3f5" {
            rect x="590" y="440" width="200" height="70" rx="8" fill="#0a1c2b" stroke="#2c5a7c" {}
            @for (i,s) in data.storms.iter().enumerate() {
                @let y=460 + i * 22;
                g {
                    line x1="602" y1=(y) x2="632" y2=(y) stroke=(s.color) stroke-width="3" {}
                    text x="640" y=(y+4) { (s.title()) }
                }
            }
        }
    }
}

pub fn point_info(data: &Data, storm: &str, index: usize) -> Option<Markup> {
    let s = data.storms.iter().find(|s| s.id == storm)?;
    let p = s.track.get(index)?;
    let status = match p.status {
        Status::Past => "Vị trí đã qua",
        Status::Current => "Vị trí hiện tại",
        Status::Forecast => "Dự báo",
    };
    Some(html! {
        div.map-info {
            b style={"color:" (s.color)} { (s.name) }
            " — " (p.t) " · Gió " (p.wind) " km/h · " (status)
            button #dismiss aria-label="Đóng" { "✕" }
        }
    })
}

pub fn shelters(data: &Data, district: &str) -> Markup {
    let list = data.in_district(district);
    let total = capacity_label(list.iter().map(|s| s.capacity).sum());
    html! {
        p.hint { (list.len()) " điểm trú ẩn · Tổng sức chứa " (total) " người" }
        div.shelter-grid {
            @for s in list {
                div.card.shelter {
                    div.shelter-top {
                        h4 { (s.name) }
                        span class=(if s.status == "Đang mở" { "chip chip-green" } else { "chip chip-yellow" }) { (s.status) }
                    }
                    p.muted { (s.address) }
                    p { "👥 Sức chứa: " b { (s.capacity) } " người · 📞 " (s.phone) }
                }
            }
        }
    }
}

pub fn progress(data: &Data, checks: &Checks) -> Markup {
    let (done, total) = data.progress(checks);
    let fraction = (done as f64 / total.max(1) as f64) * 100.0;
    html! {
        div.progress-bar { div.progress-fill style={"width:" (fraction) "%"} {} }
        span { (done) "/" (total) " hoàn thành" }
    }
}

pub fn tracker(data: &Data, checks: &Checks) -> Markup {
    html! {
        div.container {
            h1 { "Trung tâm theo dõi bão Bình Định" }
            p.updated {
                "Cập nhật: 09/11/2026 · "
                span.badge-alert-inline { "⚠ Gió giật cấp 13 — cảnh báo cấp độ rủi ro thiên tai cấp 3" }
            }
            p.mock-note { (data.label) }
            section {
                h2 { "🗺 Đường đi bão số 9 & số 10/2026" }
                div.filter-bar {
                    button.filter-btn.active data-filter="all" aria-pressed="true" { "Cả hai bão" }
                    @for s in &data.storms {
                        button.filter-btn data-filter=(s.id) aria-pressed="false" { (s.title()) " → " (s.landfall) }
                    }
                }
                div.map-wrap {
                    svg #storm-map viewBox="0 0 800 520" role="group" aria-label="Bản đồ đường đi bão số 9 và 10 năm 2026 vào Bình Định" {
                        (map(data, "all"))
                    }
                    div #detail aria-live="polite" {}
                    p.hint { "Đường liền: vị trí đã qua · Đường đứt nét: dự báo · Nhấn vào điểm bão để xem chi tiết." }
                }
            }
            section {
                h2 { "⏱ Timeline 72 giờ tới (09/11 – 12/11/2026)" }
                ol.timeline {
                    @for t in &data.timeline {
                        li class={"tl-item tl-" (t.level)} {
                            div.tl-head {
                                span.tl-time { (t.time) " · +" (t.hour) "h" }
                                span class={"chip chip-" (t.level)} { "Gió " (t.wind) " km/h" }
                            }
                            p { (t.event) }
                        }
                    }
                }
            }
            section {
                h2 { "🏫 20 điểm trú ẩn kiên cố" }
                div.filter-bar {
                    @for d in data.districts() {
                        button.filter-btn.active[d=="Tất cả"] data-district=(d) aria-pressed=((d=="Tất cả").to_string()) { (d) }
                    }
                }
                div #directory aria-live="polite" { (shelters(data, "Tất cả")) }
            }
            section {
                h2 { "✅ Checklist chuẩn bị bão" }
                div.progress-wrap #progress aria-live="polite" { (progress(data,checks)) }
                div.grid-3 {
                    @for group in &data.checklist {
                        div.card {
                            h3 { (group.group) }
                            ul.check-list {
                                @for item in &group.items {
                                    @let key=group.key(item);
                                    @let completed=checks.get(&key)==Some(&true);
                                    li {
                                        label.done[completed] {
                                            input type="checkbox" data-check=(key) checked[completed];
                                            span { (item) }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
                p.hint {
                    span #storage role="status" { (STORAGE_AVAILABLE) }
                    " Hotline hỗ trợ: " a href="tel:0396241674" { "HTK 0396241674" } "."
                }
            }
        }
    }
}
