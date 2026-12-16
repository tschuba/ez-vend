#![allow(clippy::clone_on_copy)]

use super::checkout_action_row::CheckoutActionRow;
use crate::components::{Icon, LuTrash2};
use crate::formatting::decimal_separator;
use crate::i18n::Locale;
use crate::t;
use leptos::prelude::*;

#[derive(Debug, Clone, PartialEq)]
pub enum KeyboardKey {
    Digit(u8),
    Decimal,
    Backspace,
    Clear,
}

#[component]
pub fn OnScreenKeyboard(
    #[prop(into)] is_visible: Signal<bool>,
    on_key: Callback<KeyboardKey>,
    on_add: Callback<()>,
    on_repeat: Callback<()>,
    #[prop(into)] can_repeat: Signal<bool>,
    locale: Locale,
) -> impl IntoView {
    let decimal = decimal_separator(locale).to_string();
    let backspace_label = t!("checkout.keyboard_backspace");
    let decimal_label = t!("checkout.keyboard_decimal");
    let clear_label = t!("common.clear");
    view! {
        <Show when=move || is_visible.get()>
            <div class="rounded-2xl border border-slate-200 bg-gradient-to-b from-slate-50 to-white p-3 sm:p-4 shadow-xl ring-1 ring-slate-200/60">
                <div class="space-y-3 sm:space-y-4">
                    <div class="grid grid-cols-4 gap-2">
                        <button
                            type="button"
                            class="min-h-12 sm:min-h-14 rounded-xl border border-slate-200 bg-white text-lg font-semibold text-slate-900 transition hover:bg-slate-100 focus:outline-none focus:ring-2 focus:ring-blue-500"
                            aria-label="7"
                            on:click={
                                let on_key = on_key.clone();
                                move |_| on_key.run(KeyboardKey::Digit(7))
                            }
                        >
                            "7"
                        </button>
                        <button
                            type="button"
                            class="min-h-12 sm:min-h-14 rounded-xl border border-slate-200 bg-white text-lg font-semibold text-slate-900 transition hover:bg-slate-100 focus:outline-none focus:ring-2 focus:ring-blue-500"
                            aria-label="8"
                            on:click={
                                let on_key = on_key.clone();
                                move |_| on_key.run(KeyboardKey::Digit(8))
                            }
                        >
                            "8"
                        </button>
                        <button
                            type="button"
                            class="min-h-12 sm:min-h-14 rounded-xl border border-slate-200 bg-white text-lg font-semibold text-slate-900 transition hover:bg-slate-100 focus:outline-none focus:ring-2 focus:ring-blue-500"
                            aria-label="9"
                            on:click={
                                let on_key = on_key.clone();
                                move |_| on_key.run(KeyboardKey::Digit(9))
                            }
                        >
                            "9"
                        </button>
                        <button
                            type="button"
                            class="row-span-2 min-h-12 sm:min-h-14 rounded-xl border border-amber-200 bg-amber-50 px-3 py-2 text-sm font-semibold text-amber-900 transition hover:bg-amber-100 focus:outline-none focus:ring-2 focus:ring-amber-500"
                            aria-label=backspace_label
                            on:click={
                                let on_key = on_key.clone();
                                move |_| on_key.run(KeyboardKey::Backspace)
                            }
                        >
                            <span style="font-size: 2rem;">"⌫"</span>
                        </button>
                        <button
                            type="button"
                            class="min-h-12 sm:min-h-14 rounded-xl border border-slate-200 bg-white text-lg font-semibold text-slate-900 transition hover:bg-slate-100 focus:outline-none focus:ring-2 focus:ring-blue-500"
                            aria-label="4"
                            on:click={
                                let on_key = on_key.clone();
                                move |_| on_key.run(KeyboardKey::Digit(4))
                            }
                        >
                            "4"
                        </button>
                        <button
                            type="button"
                            class="min-h-12 sm:min-h-14 rounded-xl border border-slate-200 bg-white text-lg font-semibold text-slate-900 transition hover:bg-slate-100 focus:outline-none focus:ring-2 focus:ring-blue-500"
                            aria-label="5"
                            on:click={
                                let on_key = on_key.clone();
                                move |_| on_key.run(KeyboardKey::Digit(5))
                            }
                        >
                            "5"
                        </button>
                        <button
                            type="button"
                            class="min-h-12 sm:min-h-14 rounded-xl border border-slate-200 bg-white text-lg font-semibold text-slate-900 transition hover:bg-slate-100 focus:outline-none focus:ring-2 focus:ring-blue-500"
                            aria-label="6"
                            on:click={
                                let on_key = on_key.clone();
                                move |_| on_key.run(KeyboardKey::Digit(6))
                            }
                        >
                            "6"
                        </button>
                        <button
                            type="button"
                            class="min-h-12 sm:min-h-14 rounded-xl border border-slate-200 bg-white text-lg font-semibold text-slate-900 transition hover:bg-slate-100 focus:outline-none focus:ring-2 focus:ring-blue-500"
                            aria-label="1"
                            on:click={
                                let on_key = on_key.clone();
                                move |_| on_key.run(KeyboardKey::Digit(1))
                            }
                        >
                            "1"
                        </button>
                        <button
                            type="button"
                            class="min-h-12 sm:min-h-14 rounded-xl border border-slate-200 bg-white text-lg font-semibold text-slate-900 transition hover:bg-slate-100 focus:outline-none focus:ring-2 focus:ring-blue-500"
                            aria-label="2"
                            on:click={
                                let on_key = on_key.clone();
                                move |_| on_key.run(KeyboardKey::Digit(2))
                            }
                        >
                            "2"
                        </button>
                        <button
                            type="button"
                            class="min-h-12 sm:min-h-14 rounded-xl border border-slate-200 bg-white text-lg font-semibold text-slate-900 transition hover:bg-slate-100 focus:outline-none focus:ring-2 focus:ring-blue-500"
                            aria-label="3"
                            on:click={
                                let on_key = on_key.clone();
                                move |_| on_key.run(KeyboardKey::Digit(3))
                            }
                        >
                            "3"
                        </button>
                        <button
                            type="button"
                            class="row-span-2 min-h-12 sm:min-h-14 rounded-xl border border-rose-200 bg-rose-50 px-3 py-2 text-sm font-semibold text-rose-900 transition hover:bg-rose-100 focus:outline-none focus:ring-2 focus:ring-rose-500"
                            title=clear_label
                            aria-label=clear_label
                            on:click={
                                let on_key = on_key.clone();
                                move |_| on_key.run(KeyboardKey::Clear)
                            }
                        >
                            <Icon icon=LuTrash2 class="mx-auto h-6 w-6 sm:hidden" />
                            <span class="hidden sm:inline">{clear_label}</span>
                        </button>
                        <button
                            type="button"
                            class="col-span-2 min-h-12 sm:min-h-14 rounded-xl border border-slate-200 bg-white text-lg font-semibold text-slate-900 transition hover:bg-slate-100 focus:outline-none focus:ring-2 focus:ring-blue-500"
                            aria-label="0"
                            on:click={
                                let on_key = on_key.clone();
                                move |_| on_key.run(KeyboardKey::Digit(0))
                            }
                        >
                            "0"
                        </button>
                        <button
                            type="button"
                            class="min-h-12 sm:min-h-14 rounded-xl border border-slate-200 bg-white text-lg font-semibold text-slate-900 transition hover:bg-slate-100 focus:outline-none focus:ring-2 focus:ring-blue-500"
                            aria-label=decimal_label
                            on:click={
                                let on_key = on_key.clone();
                                move |_| on_key.run(KeyboardKey::Decimal)
                            }
                        >
                            {decimal.clone()}
                        </button>
                    </div>
                    <CheckoutActionRow on_add=on_add on_repeat=on_repeat can_repeat=can_repeat />
                </div>
            </div>
        </Show>
    }
}
