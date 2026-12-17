#![allow(clippy::clone_on_copy)]

use leptos::leptos_dom::helpers::{window_event_listener_untyped, WindowListenerHandle};
use leptos::portal::Portal;
use leptos::prelude::*;
use std::sync::atomic::{AtomicUsize, Ordering};

use wasm_bindgen::JsCast;

use crate::components::{Icon, LuX};
use crate::t;

static NEXT_MODAL_ID: AtomicUsize = AtomicUsize::new(0);

/// Modal size variants
#[allow(dead_code)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ModalSize {
    Small,
    Medium,
    Large,
    XLarge,
    ExtraLarge,
    FullScreen,
}

impl ModalSize {
    fn max_width_class(&self) -> &'static str {
        match self {
            ModalSize::Small => "max-w-sm",
            ModalSize::Medium => "max-w-md",
            ModalSize::Large => "max-w-2xl",
            ModalSize::XLarge => "max-w-3xl",
            ModalSize::ExtraLarge => "max-w-4xl",
            ModalSize::FullScreen => "max-w-full",
        }
    }
}

/// Modal component properties
#[component]
pub fn Modal(
    /// Whether the modal is open
    #[prop(into)]
    show: Signal<bool>,
    /// Callback when modal should close
    on_close: impl Fn() + 'static + Clone,
    /// Modal title
    #[prop(optional, into)]
    title: Option<Signal<String>>,
    /// Optional actions rendered in the header
    #[prop(optional)]
    header_actions: Option<AnyView>,
    /// Modal size
    #[prop(default = ModalSize::Medium)]
    size: ModalSize,
    /// Whether to show close button
    #[prop(default = true)]
    show_close_button: bool,
    /// Whether clicking overlay closes modal
    #[prop(default = true)]
    close_on_overlay_click: bool,
    /// Optional actions rendered in a fixed footer
    #[prop(optional)]
    action_bar: Option<Box<dyn FnOnce() -> AnyView>>,
    /// Child content
    children: Children,
) -> impl IntoView {
    let on_close_stored = StoredValue::new_local(on_close.clone());
    // Unique per instance: several modals live in the DOM at once and a shared id
    // made every dialog take its accessible name from the first title.
    let title_id = format!(
        "modal-title-{}",
        NEXT_MODAL_ID.fetch_add(1, Ordering::Relaxed)
    );
    let close_label = t!("components.modal.close");
    let title_stored = StoredValue::new_local(title);
    let has_header_actions = header_actions.is_some();
    let has_title = title_stored.get_value().is_some();
    let has_action_bar = action_bar.is_some();
    // Build children and the action bar under a child owner of the caller. Event handlers
    // capture `Owner::current()`; built directly in the page they would pin the page owner
    // (portal DOM -> handler -> page owner) and the page would never be disposed.
    let content_owner = Owner::current().map(|o| o.child()).unwrap_or_default();
    let action_bar = action_bar.map(|build| content_owner.with(build));
    // Portal requires Fn children, but all of these (children/header_actions/action_bar)
    // are built once and only ever rendered once. Stash each behind a take-once
    // StoredValue so the portal's view closure is Fn even though it only fires once.
    let children_view = StoredValue::new_local(Some(content_owner.with(children)));
    let _content_owner_keep = StoredValue::new_local(content_owner);
    let header_actions_view = StoredValue::new_local(Some(header_actions));
    let action_bar_view = StoredValue::new_local(Some(action_bar));

    // Close on Escape key, guarded by the show check. Dropping a WindowListenerHandle does
    // not detach the listener, so remove it explicitly when the component is disposed;
    // otherwise it outlives the modal and reads a disposed `show` signal on every keydown.
    let keydown_handle: WindowListenerHandle =
        window_event_listener_untyped("keydown", move |event| {
            if !show.try_get_untracked().unwrap_or(false) {
                return;
            }
            let event: web_sys::KeyboardEvent = event.unchecked_into();
            if event.key() == "Escape" {
                on_close();
            }
        });
    on_cleanup(move || keydown_handle.remove());

    let overlay_click = move |_| {
        if close_on_overlay_click {
            on_close_stored.with_value(|f| f());
        }
    };

    let content_click = move |e: web_sys::MouseEvent| {
        e.stop_propagation();
    };

    let close_button_click = move |_| {
        on_close_stored.with_value(|f| f());
    };

    // ponytail: CSS-based show/hide instead of <Show> so non-Clone AnyView props render once
    // Portal: escapes any sticky/transformed ancestor's stacking context (e.g. the
    // booth-report icon-action row), which otherwise traps this modal's z-index and
    // lets z-20 siblings like the app footer paint on top of it.
    view! {
        <Portal>
        <div
            class=move || if show.get() {
                "fixed inset-0 z-[60] overflow-y-auto print:hidden"
            } else {
                "hidden"
            }
            aria-labelledby=has_title.then(|| title_id.clone())
            role="dialog"
            aria-modal=move || show.get().to_string()
        >
            // Overlay
            <div
                class="fixed inset-0 bg-black/50 transition-opacity"
                on:click=overlay_click
            ></div>

            // Modal container
            <div class="flex min-h-full items-center justify-center p-4">
                <div
                    class=format!(
                        "relative bg-white rounded-lg shadow-xl overflow-hidden {} w-full max-h-[calc(100vh-2rem)] flex flex-col transform transition-all",
                        size.max_width_class()
                    )
                    on:click=content_click
                >
                    // Header (static — rendered once)
                    {(has_title || has_header_actions || show_close_button).then(|| view! {
                        <div class="flex items-center justify-between p-4 border-b border-gray-200">
                            {has_title.then(|| view! {
                                <h3
                                    id=title_id.clone()
                                    class="text-lg font-semibold text-gray-900"
                                >
                                    {move || {
                                        title_stored
                                            .get_value()
                                            .map(|title| title.get())
                                            .unwrap_or_default()
                                    }}
                                </h3>
                            })}
                            <div class="flex items-center gap-2">
                                {move || header_actions_view.try_update_value(|v| v.take()).flatten()}
                                {show_close_button.then(|| view! {
                                    <button
                                        type="button"
                                        class="text-gray-400 hover:text-gray-600 focus:outline-none focus:ring-2 focus:ring-blue-500 rounded"
                                        on:click=close_button_click
                                        aria-label=close_label
                                    >
                                        <Icon icon=LuX class="w-6 h-6" />
                                    </button>
                                })}
                            </div>
                        </div>
                    })}

                    // Body
                    <div class="min-h-0 flex-1 overflow-y-auto p-4">
                        {move || children_view.try_update_value(|v| v.take()).flatten()}
                    </div>

                    {has_action_bar.then(|| view! {
                        <div class="border-t border-gray-200 bg-white p-4">
                            <div class="flex justify-end gap-2">
                                {move || action_bar_view.try_update_value(|v| v.take()).flatten()}
                            </div>
                        </div>
                    })}
                </div>
            </div>
        </div>
        </Portal>
    }
}

/// Confirmation modal with actions
#[component]
pub fn ConfirmModal(
    /// Whether the modal is open
    #[prop(into)]
    show: Signal<bool>,
    /// Callback when modal should close
    on_close: impl Fn() + 'static + Clone,
    /// Callback when confirmed
    on_confirm: impl Fn() + 'static + Clone,
    /// Modal title
    #[prop(into)]
    title: Signal<String>,
    /// Confirmation message (can be a signal or string)
    #[prop(into)]
    message: Signal<String>,
    /// Confirm button text
    #[prop(default = Signal::derive(|| "Confirm".to_string()), into)]
    confirm_text: Signal<String>,
    /// Cancel button text
    #[prop(default = Signal::derive(|| "Cancel".to_string()), into)]
    cancel_text: Signal<String>,
    /// Whether confirm action is destructive (uses danger styling)
    #[prop(default = false)]
    is_destructive: bool,
) -> impl IntoView {
    let on_close_for_confirm = on_close.clone();
    let on_close_for_cancel = on_close.clone();
    let on_close_for_modal = on_close.clone();

    let on_confirm_click = move |_| {
        on_confirm();
        on_close_for_confirm();
    };

    let on_cancel_click = move |_| {
        on_close_for_cancel();
    };

    let confirm_button_class = if is_destructive {
        "px-4 py-2 bg-red-600 text-white rounded hover:bg-red-700 focus:outline-none focus:ring-2 focus:ring-red-500"
    } else {
        "px-4 py-2 bg-blue-600 text-white rounded hover:bg-blue-700 focus:outline-none focus:ring-2 focus:ring-blue-500"
    };

    view! {
        <Modal
            show=show
            on_close=on_close_for_modal
            title=title
            size=ModalSize::Small
            action_bar=Box::new(move ||
                view! {
                    <div class="contents">
                        <button
                            type="button"
                            class="px-4 py-2 bg-gray-200 text-gray-800 rounded hover:bg-gray-300 focus:outline-none focus:ring-2 focus:ring-gray-500"
                            on:click=on_cancel_click
                        >
                            {move || cancel_text.get()}
                        </button>
                        <button
                            type="button"
                            class=confirm_button_class
                            on:click=on_confirm_click
                        >
                            {move || confirm_text.get()}
                        </button>
                    </div>
                }
                .into_any())
        >
            <div class="space-y-4">
                <p class="text-gray-700">{move || message.get()}</p>
            </div>
        </Modal>
    }
}

#[cfg(test)]
mod browser_tests {
    use super::*;
    use crate::i18n::provide_i18n;
    use std::cell::Cell;
    use std::rc::Rc;
    use wasm_bindgen_test::*;

    wasm_bindgen_test_configure!(run_in_browser);

    fn press_escape() {
        js_sys::eval("window.dispatchEvent(new KeyboardEvent('keydown', { key: 'Escape' }))")
            .unwrap();
    }

    fn uncaught_errors() -> f64 {
        js_sys::eval("window.__modal_test_errors || 0")
            .unwrap()
            .as_f64()
            .unwrap()
    }

    async fn next_tick() {
        let promise = js_sys::Promise::new(&mut |resolve, _| {
            web_sys::window()
                .unwrap()
                .set_timeout_with_callback_and_timeout_and_arguments_0(&resolve, 20)
                .unwrap();
        });
        let _ = wasm_bindgen_futures::JsFuture::from(promise).await;
    }

    #[wasm_bindgen_test]
    async fn escape_closes_open_modal_and_listener_is_removed_on_unmount() {
        // Created outside the mount so it outlives the modal's owner: a leaked listener
        // would still see `show == true` after unmount and call on_close.
        let show = RwSignal::new(true);
        let closes = Rc::new(Cell::new(0u32));
        let closes_for_modal = Rc::clone(&closes);

        let body = web_sys::window()
            .unwrap()
            .document()
            .unwrap()
            .body()
            .unwrap();
        let mount = leptos::mount::mount_to(body, move || {
            provide_i18n();
            let closes = Rc::clone(&closes_for_modal);
            view! {
                <Modal show=show on_close=move || closes.set(closes.get() + 1)>
                    <p>"content"</p>
                </Modal>
            }
        });

        // A panic inside the listener (e.g. reading a disposed signal) is thrown out of
        // the event dispatch, so count window errors instead of relying on on_close.
        js_sys::eval(
            "window.__modal_test_errors = 0; \
             window.addEventListener('error', () => { window.__modal_test_errors += 1; });",
        )
        .unwrap();

        next_tick().await;
        press_escape();
        assert_eq!(closes.get(), 1, "Escape closes the mounted modal");
        assert_eq!(uncaught_errors(), 0.0, "no error while mounted");

        drop(mount);
        next_tick().await;
        press_escape();
        assert_eq!(closes.get(), 1, "no keydown listener left after unmount");
        assert_eq!(
            uncaught_errors(),
            0.0,
            "keydown after unmount must not panic on a disposed signal"
        );
    }

    fn dialog_count() -> usize {
        js_sys::eval("document.querySelectorAll('[role=dialog]').length")
            .unwrap()
            .as_f64()
            .unwrap() as usize
    }

    #[wasm_bindgen_test]
    async fn modal_portal_is_removed_when_owner_with_click_action_is_disposed() {
        let baseline = dialog_count();
        let body = web_sys::window()
            .unwrap()
            .document()
            .unwrap()
            .body()
            .unwrap();
        let mount = leptos::mount::mount_to(body, move || {
            provide_i18n();
            let show = RwSignal::new(false);
            view! {
                <Modal
                    show=show
                    on_close=|| {}
                    action_bar=Box::new(move || {
                        view! { <button on:click=move |_| show.set(false)>"x"</button> }.into_any()
                    })
                >
                    <p>"content"</p>
                </Modal>
            }
        });
        next_tick().await;
        assert_eq!(dialog_count(), baseline + 1, "modal portal mounted");

        drop(mount);
        next_tick().await;
        assert_eq!(
            dialog_count(),
            baseline,
            "portal removed after owner disposal"
        );
    }
}
