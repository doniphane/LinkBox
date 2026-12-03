use leptos::html::Form;
use leptos::prelude::*;
use leptos_meta::{provide_meta_context, MetaTags, Stylesheet, Title};
use leptos_router::components::{Route, Router, Routes};
use leptos_router::StaticSegment;

use crate::models::{error_messages, Bookmark};
use crate::server::api::{list_bookmarks, list_tags, AddBookmark, DeleteBookmark};

/// The HTML document shell used by SSR and hydration.
pub fn shell(options: LeptosOptions) -> impl IntoView {
    view! {
        <!DOCTYPE html>
        <html lang="en">
            <head>
                <meta charset="utf-8"/>
                <meta name="viewport" content="width=device-width, initial-scale=1"/>
                <link rel="icon" href="/favicon.svg" type="image/svg+xml"/>
                <AutoReload options=options.clone() />
                <HydrationScripts options/>
                <MetaTags/>
            </head>
            <body>
                <App/>
            </body>
        </html>
    }
}

#[component]
pub fn App() -> impl IntoView {
    provide_meta_context();

    view! {
        <Stylesheet id="linkbox" href="/style.css"/>
        <Title text="LinkBox — Bookmarks"/>

        <Router>
            <Routes fallback=|| view! {
                <main class="page">
                    <p class="empty">"Page not found."</p>
                </main>
            }>
                <Route path=StaticSegment("") view=HomePage/>
            </Routes>
        </Router>
    }
}

#[component]
fn HomePage() -> impl IntoView {
    let add_bookmark = ServerAction::<AddBookmark>::new();
    let delete_bookmark = ServerAction::<DeleteBookmark>::new();
    let selected_tag = RwSignal::new(String::new());
    let add_form = NodeRef::<Form>::new();

    // Refetch whenever the tag filter changes or a mutation completes.
    let bookmarks = Resource::new(
        move || {
            (
                selected_tag.get(),
                add_bookmark.version().get(),
                delete_bookmark.version().get(),
            )
        },
        move |(tag, _, _)| list_bookmarks(tag),
    );

    // The tag list also needs to refresh after mutations.
    let tags = Resource::new(
        move || {
            (
                add_bookmark.version().get(),
                delete_bookmark.version().get(),
            )
        },
        move |_| list_tags(),
    );

    // Clear the add form after a successful submission.
    Effect::new(move |_| {
        if matches!(add_bookmark.value().get(), Some(Ok(_))) {
            if let Some(form) = add_form.get() {
                form.reset();
            }
        }
    });

    let add_feedback = move || {
        add_bookmark.value().get().map(|result| match result {
            Ok(bookmark) => view! {
                <p class="feedback success" role="status">
                    "Added " <strong>{bookmark.title}</strong> "."
                </p>
            }
            .into_any(),
            Err(error) => view! {
                <ErrorList
                    heading="Please fix the following:"
                    errors=error_messages(&error)
                />
            }
            .into_any(),
        })
    };

    let delete_feedback = move || {
        delete_bookmark
            .value()
            .get()
            .and_then(Result::err)
            .map(|error| {
                view! {
                    <ErrorList
                        heading="Could not delete the bookmark."
                        errors=error_messages(&error)
                    />
                }
                .into_any()
            })
    };

    let bookmark_list = move || {
        Suspend::new(async move {
            match bookmarks.await {
                Ok(items) if items.is_empty() => view! {
                    <p class="empty">"No bookmarks yet. Add your first one above."</p>
                }
                .into_any(),
                Ok(items) => {
                    let count = items.len();
                    let count_label =
                        format!("{count} bookmark{}", if count == 1 { "" } else { "s" });

                    view! {
                        <p class="count">{count_label}</p>
                        <ul class="bookmark-list">
                            {items
                                .into_iter()
                                .map(|bookmark| {
                                    view! {
                                        <BookmarkRow
                                            bookmark=bookmark
                                            delete_action=delete_bookmark
                                        />
                                    }
                                })
                                .collect_view()}
                        </ul>
                    }
                    .into_any()
                }
                Err(error) => view! {
                    <ErrorList
                        heading="Could not load bookmarks."
                        errors=error_messages(&error)
                    />
                }
                .into_any(),
            }
        })
    };

    view! {
        <div class="page">
            <header class="masthead">
                <div class="brand">
                    <span class="logo" aria-hidden="true">"▣"</span>
                    <h1>"LinkBox"</h1>
                </div>
                <p class="tagline">"A tiny bookmark box. Saved links, no noise."</p>
            </header>

            <main>
                <section class="panel" aria-labelledby="add-heading">
                    <h2 id="add-heading">"Add a bookmark"</h2>

                    <ActionForm action=add_bookmark node_ref=add_form>
                        <div class="form-grid">
                            <label class="field field-title">
                                <span>"Title"</span>
                                <input
                                    name="title"
                                    type="text"
                                    maxlength="200"
                                    placeholder="Leptos documentation"
                                    autocomplete="off"
                                />
                            </label>

                            <label class="field field-url">
                                <span>"URL"</span>
                                <input
                                    name="url"
                                    type="text"
                                    inputmode="url"
                                    maxlength="2048"
                                    placeholder="https://leptos.dev"
                                    autocomplete="off"
                                />
                            </label>

                            <label class="field field-tag">
                                <span>"Tag " <em>"(optional)"</em></span>
                                <input
                                    name="tag"
                                    type="text"
                                    maxlength="50"
                                    placeholder="rust"
                                    autocomplete="off"
                                />
                            </label>

                            <button
                                class="primary"
                                type="submit"
                                prop:disabled=move || add_bookmark.pending().get()
                            >
                                {move || {
                                    if add_bookmark.pending().get() {
                                        "Adding…"
                                    } else {
                                        "Add bookmark"
                                    }
                                }}
                            </button>
                        </div>
                    </ActionForm>

                    {add_feedback}
                </section>

                <section class="panel" aria-labelledby="list-heading">
                    <div class="toolbar">
                        <h2 id="list-heading">"Saved bookmarks"</h2>

                        <label class="filter" for="tag-filter">
                            <span>"Filter"</span>
                            <select
                                id="tag-filter"
                                on:change=move |event| {
                                    selected_tag.set(event_target_value(&event));
                                }
                            >
                                <option
                                    value=""
                                    selected=move || selected_tag.get().is_empty()
                                >
                                    "All tags"
                                </option>

                                <Suspense fallback=|| view! {
                                    <option value="" disabled=true>"Loading tags…"</option>
                                }>
                                    {move || {
                                        Suspend::new(async move {
                                            match tags.await {
                                                Ok(tags) => {
                                                    tags
                                                        .into_iter()
                                                        .map(|tag| {
                                                            let option_value = tag.clone();
                                                            let option_label = tag.clone();
                                                            view! {
                                                                <option
                                                                    value=tag
                                                                    selected=move || {
                                                                        selected_tag.get() == option_value
                                                                    }
                                                                >
                                                                    {option_label}
                                                                </option>
                                                            }
                                                            .into_any()
                                                        })
                                                        .collect_view()
                                                }
                                                Err(_) => {
                                                    vec![
                                                        view! {
                                                            <option value="" disabled=true>
                                                                "Tags unavailable"
                                                            </option>
                                                        }
                                                        .into_any(),
                                                    ]
                                                }
                                            }
                                        })
                                    }}
                                </Suspense>
                            </select>
                        </label>
                    </div>

                    {delete_feedback}

                    <Suspense fallback=|| view! {
                        <p class="empty">"Loading bookmarks…"</p>
                    }>
                        {bookmark_list}
                    </Suspense>
                </section>
            </main>

            <footer>
                <p>"Built with Leptos, Axum and SQLite."</p>
            </footer>
        </div>
    }
}

#[component]
fn BookmarkRow(bookmark: Bookmark, delete_action: ServerAction<DeleteBookmark>) -> impl IntoView {
    let Bookmark {
        id,
        title,
        url,
        tag,
        created_at,
    } = bookmark;

    let aria_label = format!("Delete {title}");
    let created_label = display_created_at(&created_at);
    let url_label = url.clone();

    view! {
        <li class="bookmark-card">
            <div class="bookmark-body">
                <h3>{title.clone()}</h3>
                <a
                    class="bookmark-url"
                    href=url
                    target="_blank"
                    rel="noopener noreferrer"
                >
                    {url_label}
                </a>
                <div class="bookmark-meta">
                    {tag.map(|tag| view! { <span class="tag">{tag}</span> })}
                    <time datetime=created_at>{created_label}</time>
                </div>
            </div>

            <ActionForm action=delete_action>
                <input type="hidden" name="id" value=id/>
                <button
                    class="delete"
                    type="submit"
                    aria-label=aria_label
                    title="Delete this bookmark"
                >
                    "Delete"
                </button>
            </ActionForm>
        </li>
    }
}

#[component]
fn ErrorList(#[prop(into)] heading: String, errors: Vec<String>) -> impl IntoView {
    view! {
        <div class="errors" role="alert">
            <p>{heading}</p>
            <ul>
                {errors
                    .into_iter()
                    .map(|error| view! { <li>{error}</li> })
                    .collect_view()}
            </ul>
        </div>
    }
}

fn display_created_at(timestamp: &str) -> String {
    timestamp
        .get(..16)
        .map_or_else(|| timestamp.to_string(), |value| format!("{value} UTC"))
}
