use crate::{Checks, Data, STORAGE_KEY, views};
use std::{
    cell::{Cell, RefCell},
    rc::Rc,
};
use wasm_bindgen::prelude::*;
use web_sys::{Document, Element, Event, HtmlInputElement, KeyboardEvent, MouseEvent, Window};

struct App {
    window: Window,
    doc: Document,
    data: Data,
    checks: RefCell<Checks>,
    storage_warning: Cell<bool>,
}

const STORAGE_UNAVAILABLE: &str =
    "Không thể lưu trên trình duyệt. Tiến độ chỉ giữ đến khi tải lại trang.";

type Result<T = ()> = std::result::Result<T, JsValue>;

impl App {
    fn id(&self, id: &str) -> Result<Element> {
        self.doc
            .get_element_by_id(id)
            .ok_or_else(|| format!("Missing element #{id}").into())
    }

    fn render(&self) -> Result {
        let location = self.window.location().pathname()?.to_lowercase();
        let path = location.trim_end_matches('/');
        let page = self.id("page")?;
        match path {
            "" => page.set_inner_html(include_str!("views/home.html")),
            "/about" => page.set_inner_html(include_str!("views/about.html")),
            "/tracker" => {
                page.set_inner_html(
                    &views::tracker(&self.data, &self.checks.borrow()).into_string(),
                );
                if self.storage_warning.get() {
                    self.id("storage")?
                        .set_text_content(Some(STORAGE_UNAVAILABLE));
                }
            }
            _ => page.set_inner_html(include_str!("views/notfound.html")),
        }
        let links = self.doc.query_selector_all("header a[href^='/']")?;
        for i in 0..links.length() {
            let Some(link) = links
                .item(i)
                .and_then(|node| node.dyn_into::<Element>().ok())
            else {
                continue;
            };
            let active = link
                .get_attribute("href")
                .is_some_and(|v| v.trim_end_matches('/') == path);
            link.class_list().toggle_with_force("active", active)?;
            if active {
                link.set_attribute("aria-current", "page")?;
            } else {
                link.remove_attribute("aria-current")?;
            }
        }
        Ok(())
    }

    fn select(&self, btn: &Element, attr: &str) -> Result {
        if let Some(previous) = self.doc.query_selector(&format!("button[{attr}].active"))? {
            previous.class_list().remove_1("active")?;
            previous.set_attribute("aria-pressed", "false")?;
        }
        btn.class_list().add_1("active")?;
        btn.set_attribute("aria-pressed", "true")
    }

    fn display_point(&self, target: &Element) -> Result {
        if let (Some(storm), Some(index)) = (
            target.get_attribute("data-storm"),
            target
                .get_attribute("data-index")
                .and_then(|s| s.parse().ok()),
        ) && let Some(info) = views::point_info(&self.data, &storm, index)
        {
            self.id("detail")?.set_inner_html(&info.into_string());
        }
        Ok(())
    }

    fn click(&self, target: &Element, event: &Event) -> Result {
        if let Some(link) = target.closest("a[href^='/']")?
            && let Some(path) = link.get_attribute("href")
            && matches!(path.as_str(), "/" | "/tracker" | "/about")
        {
            let mouse = event.unchecked_ref::<MouseEvent>();
            if mouse.ctrl_key()
                || mouse.shift_key()
                || mouse.alt_key()
                || mouse.meta_key()
                || mouse.button() != 0
            {
                return Ok(());
            }
            let location = self.window.location();
            let change_page = location.pathname()? != path;
            if change_page || !location.search()?.is_empty() || !location.hash()?.is_empty() {
                self.window
                    .history()?
                    .push_state_with_url(&JsValue::NULL, "", Some(&path))?;
            }
            if change_page {
                self.render()?;
            }
            event.prevent_default();
        } else if let Some(id) = target.get_attribute("data-filter") {
            self.select(target, "data-filter")?;
            self.id("storm-map")?
                .set_inner_html(&views::map(&self.data, &id).into_string());
        } else if let Some(district) = target.get_attribute("data-district") {
            self.select(target, "data-district")?;
            self.id("directory")?
                .set_inner_html(&views::shelters(&self.data, &district).into_string());
        } else if target.id() == "dismiss" {
            self.id("detail")?.set_inner_html("");
        } else if let Some(point) = target.closest("[data-storm]")? {
            self.display_point(&point)?;
        }
        Ok(())
    }

    fn save(&self, checks: &Checks) -> Result {
        let store = self.window.local_storage()?.ok_or("Storage disabled")?;
        let value = serde_json::to_string(checks).map_err(|e| e.to_string())?;
        store.set_item(STORAGE_KEY, &value)
    }

    fn change(&self, target: &Element) -> Result {
        if let Some(input) = target.dyn_ref::<HtmlInputElement>()
            && let Some(key) = target.get_attribute("data-check")
        {
            let checked = input.checked();
            let mut checks = self.checks.borrow_mut();
            checks.insert(key, checked);
            if let Some(label) = target.closest("label")? {
                label.class_list().toggle_with_force("done", checked)?;
            }
            self.id("progress")?
                .set_inner_html(&views::progress(&self.data, &checks).into_string());
            let failed = self.save(&checks).is_err();
            self.storage_warning.set(failed);
            self.id("storage")?.set_text_content(Some(if failed {
                STORAGE_UNAVAILABLE
            } else {
                views::STORAGE_AVAILABLE
            }));
        }
        Ok(())
    }

    fn handle(&self, event: Event) -> Result {
        if event.type_() == "popstate" {
            return self.render();
        }
        let Some(target) = event
            .target()
            .and_then(|node| node.dyn_into::<Element>().ok())
        else {
            return Ok(());
        };
        match event.type_().as_str() {
            "click" => self.click(&target, &event),
            "change" => self.change(&target),
            "keydown"
                if target.has_attribute("data-storm")
                    && matches!(
                        event.unchecked_ref::<KeyboardEvent>().key().as_str(),
                        "Enter" | " "
                    ) =>
            {
                event.prevent_default();
                self.display_point(&target)
            }
            _ => Ok(()),
        }
    }
}

#[wasm_bindgen(start)]
pub fn start() -> Result {
    let window = web_sys::window().ok_or("Missing window")?;
    let doc = window.document().ok_or("Missing document")?;
    let stored = window
        .local_storage()
        .ok()
        .flatten()
        .and_then(|storage| storage.get_item(STORAGE_KEY).ok());
    let storage_warning = Cell::new(stored.is_none());
    let checks = stored
        .flatten()
        .and_then(|json| serde_json::from_str(&json).ok())
        .unwrap_or_default();
    let data = Data::load().map_err(|e| e.to_string())?;
    let app = Rc::new(App {
        window,
        doc,
        data,
        checks: RefCell::new(checks),
        storage_warning,
    });
    app.render()?;
    // One listener for the SPA lifetime, including all subsequent route changes.
    let delegate = app.clone();
    let handler = Closure::<dyn Fn(Event)>::new(move |event| {
        if let Err(error) = delegate.handle(event) {
            wasm_bindgen::throw_val(error);
        }
    });
    for event in ["click", "change", "keydown", "popstate"] {
        app.window
            .add_event_listener_with_callback(event, handler.as_ref().unchecked_ref())?;
    }
    handler.forget();
    Ok(())
}
