//! # Spec
//!
//! The machine-readable component spec: for every component, the platform features it uses
//! with per-browser first-supporting versions, its fallback, and whether it needs script.
//! `spec/components.json` and the README feature matrix are generated from [`SPECS`] and
//! tests keep all three in sync, so this file is the single place to edit.
//!
//! Versions come from MDN browser-compat-data (checked September 2026). `"no"` means the
//! browser has not shipped the feature; the component then relies on its fallback there.
//!
//! ```rust
//! use loco_ui::spec::{SPECS, to_json, markdown_table};
//! assert!(SPECS.iter().any(|c| c.module == "dialog"));
//! assert!(to_json().starts_with("{\n  \"components\": ["));
//! assert!(markdown_table().starts_with("| Component |"));
//! ```

/// First version of each engine that supports a feature; `"no"` when unshipped.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Baseline {
    /// First Chrome version, or `"no"`.
    pub chrome: &'static str,
    /// First Firefox version, or `"no"`.
    pub firefox: &'static str,
    /// First Safari version, or `"no"`.
    pub safari: &'static str,
}

/// One platform feature a component relies on. `name` must appear verbatim in the
/// component's `//!` doc header (a test checks it).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Feature {
    /// The feature as written in the component's doc header.
    pub name: &'static str,
    /// Where it shipped.
    pub baseline: Baseline,
}

/// Whether the component's job can be done without script.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NeedsJs {
    /// Fully scriptless.
    No,
    /// Scriptless for the stated part; the rest needs script.
    Partial(&'static str),
}

/// What a component's layout answers to (M34): its own container's width (`@container`,
/// breakpoints at 30 and 48rem), its content (it wraps or stacks by itself, no breakpoint),
/// the viewport (the page frame and what covers it), or nothing (it draws no layout).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Responsive {
    /// `@container` rules on its own box.
    Container,
    /// One layout that wraps or stacks by its own content.
    Content,
    /// Media queries on the viewport: the page frame, modals, sheets and corner stacks.
    Viewport,
    /// Draws no layout of its own.
    None,
}

impl Responsive {
    /// As the README matrix and the JSON write it.
    pub fn as_str(self) -> &'static str {
        match self {
            Responsive::Container => "container",
            Responsive::Content => "content",
            Responsive::Viewport => "viewport",
            Responsive::None => "-",
        }
    }
}

/// A component's entry in the spec.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ComponentSpec {
    /// Human name, as in the README matrix.
    pub name: &'static str,
    /// File name under `loco-ui/src/` without `.rs`.
    pub module: &'static str,
    /// The library whose look it follows (M34), `"-"` for none.
    pub look: &'static str,
    /// What its layout answers to.
    pub responsive: Responsive,
    /// Platform features it relies on, in the order the header lists them.
    pub features: &'static [Feature],
    /// What happens in a browser missing any of the features.
    pub fallback: &'static str,
    /// The verdict.
    pub needs_js: NeedsJs,
}

const fn b(chrome: &'static str, firefox: &'static str, safari: &'static str) -> Baseline {
    Baseline {
        chrome,
        firefox,
        safari,
    }
}

const fn f(name: &'static str, baseline: Baseline) -> Feature {
    Feature { name, baseline }
}

const ALWAYS: Baseline = b("1", "1", "1");
const COOKIE: Feature = f("cookie", ALWAYS);
const DETAILS_NAME: Feature = f("<details name", b("120", "130", "17.2"));
const DETAILS_CONTENT: Feature = f("::details-content", b("131", "143", "18.4"));
const PREFERS_COLOR_SCHEME: Feature = f("prefers-color-scheme", b("76", "67", "12.1"));
/// The showpiece effects (M30): what `.shimmer()`, `.beam()`, `.glow()`, `.gradient_border()`,
/// `.reveal()` and the marquee need; each is at rest without it.
const TRANSLATE: Feature = f("translate", b("104", "72", "14.1"));
const MASK_COMPOSITE: Feature = f("mask-composite", b("120", "53", "15.4"));
const COLOR_MIX: Feature = f("color-mix()", b("111", "113", "16.2"));
const IN_OKLCH: Feature = f("linear-gradient(in oklch", b("111", "127", "16.2"));
const VIEW_TIMELINE: Feature = f("animation-timeline: view()", b("115", "no", "26"));

/// Every component, in README order.
pub const SPECS: &[ComponentSpec] = &[
    ComponentSpec {
        name: "Enhancement script",
        module: "enhance",
        look: "-",
        responsive: Responsive::None,
        features: &[
            f("fetch", b("42", "39", "10.1")),
            f("history.pushState", b("5", "4", "5")),
            f("document.startViewTransition", b("111", "144", "18")),
            f("CustomEvent", b("15", "11", "6")),
            f("HTML drag and drop", b("4", "3.5", "3.1")),
            f("setPointerCapture", b("55", "59", "13")),
        ],
        fallback: "none needed: without the script every form and link is a normal navigation and every data-lui-* attribute is inert",
        needs_js: NeedsJs::No,
    },
    ComponentSpec {
        name: "Layout",
        module: "layout",
        look: "Radix Themes scales and depth, a Linear / Magic UI finish",
        responsive: Responsive::Content,
        features: &[
            f("@view-transition", b("126", "no", "18.2")),
            PREFERS_COLOR_SCHEME,
            f("custom properties", b("49", "31", "9.1")),
            f("@layer", b("99", "97", "15.4")),
            f("light-dark()", b("123", "120", "17.5")),
            f("forced-colors", b("89", "89", "16")),
        ],
        fallback: "plain navigations (root never cross-fades); without light-dark() the page is unthemed black on white",
        needs_js: NeedsJs::No,
    },
    ComponentSpec {
        name: "Capability beacons",
        module: "caps",
        look: "-",
        responsive: Responsive::None,
        features: &[
            f("@supports", b("28", "22", "9")),
            f("selector()", b("83", "69", "14.1")),
            f("background images", ALWAYS),
            f("cookies", ALWAYS),
        ],
        fallback: "unknown browser gets every fallback; the first view always does",
        needs_js: NeedsJs::No,
    },
    ComponentSpec {
        name: "Button",
        module: "button",
        look: "Radix Themes Button",
        responsive: Responsive::Content,
        features: &[
            f("invoker commands", b("135", "144", "26.2")),
            f("popovertarget", b("114", "125", "17")),
            f("aria-busy", ALWAYS),
            f("prefers-reduced-motion", b("74", "63", "10.1")),
            TRANSLATE,
        ],
        fallback: "a popover command becomes popovertarget; other commands need the component's own fallback; a shimmer button is at rest without translate",
        needs_js: NeedsJs::No,
    },
    ComponentSpec {
        name: "Input, checkbox, switch, radio group",
        module: "input",
        look: "Radix Themes TextField, Checkbox, Switch, RadioGroup and RadioCards",
        responsive: Responsive::Container,
        features: &[
            f("constraint validation", b("10", "4", "10.1")),
            f("type=date", b("20", "57", "14.1")),
            f(":user-invalid", b("119", "88", "16.5")),
            f("role=\"switch\"", ALWAYS),
            f("appearance: none", b("84", "80", "15.4")),
            f("<fieldset>", ALWAYS),
            IN_OKLCH,
        ],
        fallback: "none needed: native controls; the switch stays a checkbox without appearance: none; a gradient border is a plain one without in oklch gradients",
        needs_js: NeedsJs::Partial(
            "a live character count while typing needs the enhancement script",
        ),
    },
    ComponentSpec {
        name: "Badge",
        module: "badge",
        look: "Radix Themes Badge",
        responsive: Responsive::Content,
        features: &[f("<span>", ALWAYS), TRANSLATE],
        fallback: "none needed; a shimmer badge is at rest without translate",
        needs_js: NeedsJs::No,
    },
    ComponentSpec {
        name: "Card",
        module: "card",
        look: "Radix Themes Card",
        responsive: Responsive::Content,
        features: &[
            f("grid", b("57", "52", "10.1")),
            f("conic-gradient", b("69", "83", "12.1")),
            f("@property", b("85", "128", "16.4")),
            MASK_COMPOSITE,
            COLOR_MIX,
            IN_OKLCH,
            VIEW_TIMELINE,
        ],
        fallback: "none needed; each showpiece effect is at rest without its feature or under reduced motion",
        needs_js: NeedsJs::No,
    },
    ComponentSpec {
        name: "Icon",
        module: "icon",
        look: "Lucide",
        responsive: Responsive::Content,
        features: &[f("<svg>", b("4", "3", "3.2")), f("role=\"img\"", ALWAYS)],
        fallback: "none needed",
        needs_js: NeedsJs::No,
    },
    ComponentSpec {
        name: "Avatar",
        module: "avatar",
        look: "Radix Themes Avatar",
        responsive: Responsive::Content,
        features: &[
            f("alt=\"\"", ALWAYS),
            f("loading=\"lazy\"", b("77", "75", "15.4")),
            f("role=\"img\"", ALWAYS),
        ],
        fallback: "the initials are the fallback",
        needs_js: NeedsJs::No,
    },
    ComponentSpec {
        name: "Stack",
        module: "stack",
        look: "-",
        responsive: Responsive::Content,
        features: &[f("gap", b("84", "63", "14.1"))],
        fallback: "none needed",
        needs_js: NeedsJs::No,
    },
    ComponentSpec {
        name: "Cluster",
        module: "cluster",
        look: "-",
        responsive: Responsive::Content,
        features: &[
            f("flex-wrap", b("29", "28", "9")),
            f("gap", b("84", "63", "14.1")),
        ],
        fallback: "none needed",
        needs_js: NeedsJs::No,
    },
    ComponentSpec {
        name: "Grid",
        module: "grid",
        look: "-",
        responsive: Responsive::Content,
        features: &[
            f("repeat(auto-fill", b("57", "52", "10.1")),
            f("min(", b("79", "75", "11.1")),
        ],
        fallback: "none needed",
        needs_js: NeedsJs::No,
    },
    ComponentSpec {
        name: "Split",
        module: "split",
        look: "-",
        responsive: Responsive::Content,
        features: &[
            f("flex-wrap", b("29", "28", "9")),
            f("min-inline-size", b("57", "41", "12.1")),
        ],
        fallback: "none needed",
        needs_js: NeedsJs::No,
    },
    ComponentSpec {
        name: "Calendar",
        module: "calendar",
        look: "shadcn Calendar",
        responsive: Responsive::Content,
        features: &[
            f("<table>", ALWAYS),
            f("aria-current=\"date\"", ALWAYS),
            f("role=\"radiogroup\"", ALWAYS),
            f(":has(:checked)", b("105", "121", "15.4")),
        ],
        fallback: "without :has() the picked radio's day is not filled in; it is still checked and posts",
        needs_js: NeedsJs::Partial(
            "changing month in place and arrow-key moves between days need script",
        ),
    },
    ComponentSpec {
        name: "Date picker",
        module: "date_picker",
        look: "shadcn Date Picker",
        responsive: Responsive::Content,
        features: &[
            f("popover", b("114", "125", "17")),
            f("anchor-name", b("125", "147", "26")),
            f("<input type=\"date\">", b("20", "57", "14.1")),
        ],
        fallback: "without popover the calendar is laid out in the form; .native() is the browser's own control",
        needs_js: NeedsJs::Partial(
            "writing the picked day onto the button before the form is sent needs script",
        ),
    },
    ComponentSpec {
        name: "Dialog",
        module: "dialog",
        look: "Radix Themes Dialog and AlertDialog",
        responsive: Responsive::Viewport,
        features: &[
            f("<dialog>", b("37", "98", "15.4")),
            f("command=\"show-modal\"", b("135", "144", "26.2")),
            f("<form method=\"dialog\">", b("37", "98", "15.4")),
            f("closedby", b("134", "141", "26")),
            f("@starting-style", b("117", "129", "17.5")),
            f(
                "transition-behavior: allow-discrete",
                b("117", "129", "17.4"),
            ),
        ],
        fallback: "link to #id opens it through a :target rule, chosen server-side; the confirm footer is a plain form either way",
        needs_js: NeedsJs::No,
    },
    ComponentSpec {
        name: "Popover menu",
        module: "popover",
        look: "Radix Themes Popover and DropdownMenu",
        responsive: Responsive::Content,
        features: &[
            f("popover", b("114", "125", "17")),
            f("anchor-name", b("125", "147", "26")),
            f("@starting-style", b("117", "129", "17.5")),
            f(
                "transition-behavior: allow-discrete",
                b("117", "129", "17.4"),
            ),
        ],
        fallback: "no anchor: UA-centred popover; no popover: <details> dropdown (submenus nested); actions are plain post forms either way",
        needs_js: NeedsJs::No,
    },
    ComponentSpec {
        name: "Tabs",
        module: "tabs",
        look: "Radix Themes Tabs and TabNav",
        responsive: Responsive::Container,
        features: &[
            f("hidden", ALWAYS),
            f("view-transition-name", b("111", "144", "18")),
            f("container query", b("105", "110", "16")),
        ],
        fallback: "no view transitions: the chip appears on the new tab; the narrow-screen select has a Go button; without container queries the tabs keep their narrow layout",
        needs_js: NeedsJs::No,
    },
    ComponentSpec {
        name: "Accordion",
        module: "accordion",
        look: "shadcn Accordion",
        responsive: Responsive::Content,
        features: &[f("hidden", ALWAYS)],
        fallback: "none needed: every toggle, expand and collapse is a link",
        needs_js: NeedsJs::No,
    },
    ComponentSpec {
        name: "Combobox",
        module: "combobox",
        look: "shadcn Combobox",
        responsive: Responsive::Content,
        features: &[
            f("<datalist>", b("20", "4", "12.1")),
            f("<optgroup>", b("20", "4", "12.1")),
            f("<search>", b("118", "118", "17")),
            f("aria-live", b("1", "1", "1")),
        ],
        fallback: "none needed: chips, results and the create row are links and forms",
        needs_js: NeedsJs::Partial(
            "static suggestions and per-submit results; live filtering and arrow keys into the results need script",
        ),
    },
    ComponentSpec {
        name: "Load-more list",
        module: "pager",
        look: "shadcn Pagination",
        responsive: Responsive::Content,
        features: &[
            f("view-transition-name", b("111", "144", "18")),
            f("scroll-margin", b("69", "90", "14.1")),
        ],
        fallback: "plain navigation to ?page=n#more",
        needs_js: NeedsJs::Partial("click-to-load; scroll-to-load needs script"),
    },
    ComponentSpec {
        name: "Table",
        module: "table",
        look: "shadcn data table, Origin UI",
        responsive: Responsive::Container,
        features: &[
            f("?sort.<id>=<col>", b("1", "1", "1")),
            f("<search>", b("118", "118", "17")),
            f("aria-sort", b("1", "1", "1")),
            f("form attribute", b("10", "4", "5.1")),
            f("<details>", b("12", "49", "6")),
            f("<colgroup>", b("1", "1", "1")),
            f("tabular-nums", b("52", "34", "9.1")),
            f("position: sticky", b("56", "32", "13")),
            f("view-transition-name", b("111", "144", "18")),
            f("aria-busy", b("1", "1", "1")),
            f("container query", b("105", "110", "16")),
        ],
        fallback: "without container queries the table keeps its narrow form, low-priority columns listed under the first cell; otherwise none needed: sorting, filtering, column choice and the bulk form are plain navigations and posts; select-all posts `all=1` with the query instead of ticking boxes",
        needs_js: NeedsJs::No,
    },
    ComponentSpec {
        name: "Paged table",
        module: "paged_table",
        look: "shadcn data table, Origin UI",
        responsive: Responsive::Container,
        features: &[
            f("?page.<id>=n", b("1", "1", "1")),
            f("<select>", b("1", "1", "1")),
            f("<input type=\"number\">", b("6", "29", "5.1")),
            f("<output>", b("10", "4", "7")),
        ],
        fallback: "none needed: every control is a link or a form",
        needs_js: NeedsJs::No,
    },
    ComponentSpec {
        name: "Wizard",
        module: "wizard",
        look: "Origin UI Stepper",
        responsive: Responsive::Container,
        features: &[
            f("<form method=\"post\">", b("1", "1", "1")),
            f("aria-current=\"step\"", b("1", "1", "1")),
            f("<fieldset>", b("1", "1", "1")),
            f("formnovalidate", b("4", "4", "5")),
            f("<progress>", b("8", "16", "6")),
        ],
        fallback: "none needed: one form per step, PRG between them",
        needs_js: NeedsJs::No,
    },
    ComponentSpec {
        name: "Validated form",
        module: "form",
        look: "shadcn Forms, Radix Themes",
        responsive: Responsive::Container,
        features: &[
            f("required", b("4", "4", "5")),
            f("pattern", b("4", "4", "5")),
            f(":user-invalid", b("119", "88", "16.5")),
            f("<fieldset>", b("1", "1", "1")),
            f("<output>", b("10", "4", "7")),
            f("type=date", b("20", "57", "14.1")),
            f("accept", b("1", "1", "1")),
            f("field-sizing", b("123", "no", "no")),
        ],
        fallback: "server re-renders with messages; no early styling; textareas keep their rows; the counter shows the submitted length",
        needs_js: NeedsJs::No,
    },
    ComponentSpec {
        name: "Error summary",
        module: "error_summary",
        look: "shadcn Alert (destructive)",
        responsive: Responsive::Content,
        features: &[
            f("role=\"alert\"", ALWAYS),
            f("aria-labelledby", ALWAYS),
            f("autofocus", b("79", "110", "15.4")),
        ],
        fallback: "where autofocus only works on form controls the summary is still first in the form and read out as an alert",
        needs_js: NeedsJs::Partial("moving the focus into the field a link points to needs script"),
    },
    ComponentSpec {
        name: "Counter",
        module: "counter",
        look: "-",
        responsive: Responsive::None,
        features: &[
            f("<form method=\"post\">", ALWAYS),
            f("<button name value>", ALWAYS),
            f("<input type=\"number\">", b("6", "29", "5.1")),
            COOKIE,
        ],
        fallback: "none needed",
        needs_js: NeedsJs::No,
    },
    ComponentSpec {
        name: "Theme toggle",
        module: "theme",
        look: "Radix Themes SegmentedControl",
        responsive: Responsive::Content,
        features: &[
            PREFERS_COLOR_SCHEME,
            f("color-scheme", b("81", "96", "13")),
            COOKIE,
        ],
        fallback: "OS preference",
        needs_js: NeedsJs::No,
    },
    ComponentSpec {
        name: "Flash",
        module: "flash",
        look: "Radix Themes Callout",
        responsive: Responsive::Content,
        features: &[
            COOKIE,
            f("role=\"status\"", ALWAYS),
            f("role=\"alert\"", ALWAYS),
            f("@keyframes", b("43", "16", "9")),
            f("prefers-reduced-motion", b("74", "63", "10.1")),
        ],
        fallback: "without CSS animations the message stays",
        needs_js: NeedsJs::No,
    },
    ComponentSpec {
        name: "UI state",
        module: "state",
        look: "-",
        responsive: Responsive::None,
        features: &[
            f("links", ALWAYS),
            f("cookies", ALWAYS),
            f("303 See Other", ALWAYS),
        ],
        fallback: "without cookies, state still travels in links on one page",
        needs_js: NeedsJs::No,
    },
    ComponentSpec {
        name: "Select",
        module: "select",
        look: "Radix Themes Select",
        responsive: Responsive::Content,
        features: &[
            f("<selectedcontent>", b("135", "no", "27")),
            f("appearance: base-select", b("135", "no", "27")),
            f("<optgroup label>", ALWAYS),
            f("formmethod", b("9", "4", "5.1")),
        ],
        fallback: "plain <select>, chosen server-side",
        needs_js: NeedsJs::No,
    },
    ComponentSpec {
        name: "Range",
        module: "range",
        look: "Radix Themes Slider",
        responsive: Responsive::Content,
        features: &[
            f("<input type=\"range\">", b("4", "23", "3.1")),
            f("<datalist>", b("20", "110", "12.1")),
            f("pointer-events", ALWAYS),
        ],
        fallback: "ticks not drawn",
        needs_js: NeedsJs::Partial("value shown after submit; live mirroring needs script"),
    },
    ComponentSpec {
        name: "Color",
        module: "color",
        look: "Radix Themes TextField",
        responsive: Responsive::Content,
        features: &[
            f("<input type=\"color\">", b("20", "29", "12.1")),
            f("color-mix()", b("111", "113", "16.2")),
        ],
        fallback: "text field accepting #rrggbb",
        needs_js: NeedsJs::No,
    },
    ComponentSpec {
        name: "Streaming",
        module: "stream",
        look: "Radix Themes Skeleton",
        responsive: Responsive::None,
        features: &[
            f(
                "<template shadowrootmode=\"open\">",
                b("111", "123", "16.4"),
            ),
            f("<slot name", b("53", "63", "10")),
            f("Chunked transfer", ALWAYS),
        ],
        fallback: "in-order streaming with in-place splicing",
        needs_js: NeedsJs::No,
    },
    ComponentSpec {
        name: "Upload",
        module: "upload",
        look: "Origin UI file upload",
        responsive: Responsive::Container,
        features: &[
            f("<input type=\"file\" accept multiple>", ALWAYS),
            f("<progress>", b("6", "6", "6")),
            f("loading=\"lazy\"", b("77", "75", "15.4")),
        ],
        fallback: "none needed: a plain multipart post; the progress bar needs the enhancement script",
        needs_js: NeedsJs::Partial("upload progress and a preview before sending need script"),
    },
    ComponentSpec {
        name: "Kanban",
        module: "kanban",
        look: "Dice UI Kanban",
        responsive: Responsive::Container,
        features: &[
            f("<form method=\"post\">", ALWAYS),
            f("scroll-snap-type", b("69", "68", "11")),
            f("view-transition-name", b("111", "144", "18")),
            f("@container", b("105", "110", "16")),
        ],
        fallback: "without view transitions a moved card is simply in its new column; without container queries the board keeps its narrow, snapping form",
        needs_js: NeedsJs::Partial("drag and drop and reordering within a column need script"),
    },
    ComponentSpec {
        name: "Sortable list",
        module: "sortable",
        look: "Dioxus Components drag and drop list",
        responsive: Responsive::Content,
        features: &[
            f("<form method=\"post\">", ALWAYS),
            f("view-transition-name", b("111", "144", "18")),
            f("@media (scripting: enabled)", b("120", "113", "17")),
        ],
        fallback: "without view transitions a moved item is simply in its new place",
        needs_js: NeedsJs::Partial(
            "dragging needs the script; the named buttons move items one place at a time without it",
        ),
    },
    ComponentSpec {
        name: "Alert",
        module: "alert",
        look: "Radix Themes Callout",
        responsive: Responsive::Content,
        features: &[f("role=\"alert\"", ALWAYS), f("role=\"status\"", ALWAYS)],
        fallback: "none needed",
        needs_js: NeedsJs::No,
    },
    ComponentSpec {
        name: "Progress",
        module: "progress",
        look: "Tremor ProgressBar",
        responsive: Responsive::Content,
        features: &[
            f("<progress>", b("6", "6", "6")),
            f("appearance: none", b("84", "80", "15.4")),
        ],
        fallback: "without the pseudo-elements a browser draws its own bar",
        needs_js: NeedsJs::Partial("moving on its own needs a streamed page or the script"),
    },
    ComponentSpec {
        name: "Meter",
        module: "meter",
        look: "Tremor CategoryBar colours",
        responsive: Responsive::Content,
        features: &[f("<meter>", b("6", "16", "6"))],
        fallback: "without the pseudo-elements a browser draws its own meter",
        needs_js: NeedsJs::No,
    },
    ComponentSpec {
        name: "Tooltip",
        module: "tooltip",
        look: "Radix Themes Tooltip",
        responsive: Responsive::Content,
        features: &[
            f(":focus-within", b("60", "52", "10.1")),
            f("@media (hover: none)", b("41", "64", "9")),
        ],
        fallback: "none needed",
        needs_js: NeedsJs::Partial("Escape to close needs script"),
    },
    ComponentSpec {
        name: "Separator",
        module: "separator",
        look: "Radix Themes Separator",
        responsive: Responsive::Content,
        features: &[f("<hr>", ALWAYS), f("aria-orientation", ALWAYS)],
        fallback: "none needed",
        needs_js: NeedsJs::No,
    },
    ComponentSpec {
        name: "Toast",
        module: "toast",
        look: "shadcn Sonner",
        responsive: Responsive::Viewport,
        features: &[
            f("position: fixed", ALWAYS),
            f("role=\"status\"", ALWAYS),
            f("role=\"alert\"", ALWAYS),
            f("@keyframes", b("43", "16", "9")),
            f("prefers-reduced-motion", b("74", "63", "10.1")),
            f("@starting-style", b("117", "129", "17.5")),
        ],
        fallback: "without CSS animations toasts stay until the next page",
        needs_js: NeedsJs::No,
    },
    ComponentSpec {
        name: "Breadcrumbs",
        module: "breadcrumbs",
        look: "shadcn Breadcrumb",
        responsive: Responsive::Container,
        features: &[
            f("aria-current=\"page\"", ALWAYS),
            f("::before", ALWAYS),
            f("<details>", b("12", "49", "6")),
        ],
        fallback: "none needed",
        needs_js: NeedsJs::No,
    },
    ComponentSpec {
        name: "Skeleton",
        module: "skeleton",
        look: "Radix Themes Skeleton",
        responsive: Responsive::Content,
        features: &[
            f("aria-busy", ALWAYS),
            f("role=\"status\"", ALWAYS),
            f("@keyframes", b("43", "16", "9")),
            f("prefers-reduced-motion", b("74", "63", "10.1")),
        ],
        fallback: "without CSS animations the bars are still",
        needs_js: NeedsJs::No,
    },
    ComponentSpec {
        name: "Empty state",
        module: "empty_state",
        look: "shadcn Empty",
        responsive: Responsive::Content,
        features: &[f("<form method=\"post\">", ALWAYS)],
        fallback: "none needed",
        needs_js: NeedsJs::No,
    },
    ComponentSpec {
        name: "Stat",
        module: "stat",
        look: "Tremor KPI cards",
        responsive: Responsive::Content,
        features: &[f("repeat(auto-fit", b("57", "52", "10.1")), VIEW_TIMELINE],
        fallback: "none needed; a reveal tile is shown in place without animation-timeline",
        needs_js: NeedsJs::No,
    },
    ComponentSpec {
        name: "Chart",
        module: "chart",
        look: "Tremor AreaChart, BarChart, LineChart",
        responsive: Responsive::Container,
        features: &[
            f("<svg>", b("7", "4", "5.1")),
            f("role=\"img\"", ALWAYS),
            f("<title>", ALWAYS),
            f("CSS custom properties in SVG", b("49", "31", "9.1")),
        ],
        fallback: "none needed",
        needs_js: NeedsJs::Partial(
            "zoom, pan and a crosshair that follows the pointer need script",
        ),
    },
    ComponentSpec {
        name: "Sidebar",
        module: "sidebar",
        look: "shadcn Sidebar",
        responsive: Responsive::Content,
        features: &[f("aria-current=\"page\"", ALWAYS), DETAILS_CONTENT],
        fallback: "the plain column, with no fold button, without ::details-content",
        needs_js: NeedsJs::Partial("collapsing to an icon rail kept between pages needs script"),
    },
    ComponentSpec {
        name: "Navigation menu",
        module: "nav_menu",
        look: "shadcn Navigation Menu",
        responsive: Responsive::Container,
        features: &[
            f("popover", b("114", "125", "17")),
            f("aria-current=\"page\"", ALWAYS),
        ],
        fallback: "a <details> dropdown without popover; a centred panel without anchor positioning",
        needs_js: NeedsJs::Partial("opening a panel on hover needs script"),
    },
    ComponentSpec {
        name: "Description list",
        module: "description_list",
        look: "Radix Themes DataList",
        responsive: Responsive::Container,
        features: &[
            f("<dl>", ALWAYS),
            f("@container", b("105", "110", "16")),
            f("subgrid", b("117", "71", "16")),
        ],
        fallback: "without container queries the terms stay above their details; without subgrid the term column is a fixed 10rem",
        needs_js: NeedsJs::No,
    },
    ComponentSpec {
        name: "Toggle group",
        module: "toggle_group",
        look: "Radix Themes SegmentedControl",
        responsive: Responsive::Content,
        features: &[
            f("<fieldset>", ALWAYS),
            f(":checked", ALWAYS),
            f(":focus-visible", b("86", "85", "15.4")),
        ],
        fallback: "none needed",
        needs_js: NeedsJs::Partial(
            "applying a choice the moment it is pressed needs script (or the form's submit)",
        ),
    },
    ComponentSpec {
        name: "Context menu",
        module: "context_menu",
        look: "Radix Themes ContextMenu",
        responsive: Responsive::Content,
        features: &[
            f("popover", b("114", "125", "17")),
            f("popovertarget", b("114", "125", "17")),
        ],
        fallback: "that of the popover menu: a <details> dropdown",
        needs_js: NeedsJs::Partial("opening on right-click or a long press needs script"),
    },
    ComponentSpec {
        name: "One-time code",
        module: "input_otp",
        look: "shadcn Input OTP, Origin UI",
        responsive: Responsive::Content,
        features: &[
            f("autocomplete=\"one-time-code\"", b("84", "no", "12")),
            f("inputmode=\"numeric\"", b("66", "95", "12.1")),
            f("pattern", b("4", "4", "5")),
        ],
        fallback: "a plain spaced-out field; without autocomplete the code is typed or pasted",
        needs_js: NeedsJs::No,
    },
    ComponentSpec {
        name: "Drawer",
        module: "drawer",
        look: "shadcn Sheet and Drawer",
        responsive: Responsive::Viewport,
        features: &[
            f("<dialog>", b("37", "98", "15.4")),
            f("command=\"show-modal\"", b("135", "144", "26.2")),
            f("closedby", b("134", "141", "26")),
            f("@starting-style", b("117", "129", "17.5")),
            f(
                "transition-behavior: allow-discrete",
                b("117", "129", "17.4"),
            ),
            f("@media", ALWAYS),
        ],
        fallback: "link to #id and a :target rule; open from the server",
        needs_js: NeedsJs::No,
    },
    ComponentSpec {
        name: "Command palette",
        module: "palette",
        look: "shadcn Command",
        responsive: Responsive::Viewport,
        features: &[
            f("popover", b("114", "125", "17")),
            f("<datalist>", b("20", "4", "12.1")),
            f("<search>", b("118", "118", "17")),
            f("accesskey", ALWAYS),
        ],
        fallback: "a <details> disclosure with the same form",
        needs_js: NeedsJs::Partial(
            "arrow keys through live results and a global Ctrl+K need script",
        ),
    },
    ComponentSpec {
        name: "Marquee",
        module: "marquee",
        look: "Magic UI Marquee",
        responsive: Responsive::Content,
        features: &[
            f("inert", b("102", "112", "15.5")),
            TRANSLATE,
            f("animation-play-state", b("43", "16", "9")),
            f("mask-image", b("120", "53", "15.4")),
        ],
        fallback: "at rest: the items wrap and the copy is hidden, without translate or under reduced motion",
        needs_js: NeedsJs::No,
    },
    ComponentSpec {
        name: "Heading",
        module: "heading",
        look: "Radix Themes Heading",
        responsive: Responsive::None,
        features: &[
            f("<h1>", ALWAYS),
            f("text-wrap: balance", b("114", "121", "17.5")),
            f("text-box", b("133", "no", "18.2")),
        ],
        fallback: "untrimmed line box without text-box; greedy line breaks without balance",
        needs_js: NeedsJs::No,
    },
    ComponentSpec {
        name: "Text",
        module: "text",
        look: "Radix Themes Text",
        responsive: Responsive::None,
        features: &[f("text-overflow: ellipsis", b("1", "7", "1.3"))],
        fallback: "none needed",
        needs_js: NeedsJs::No,
    },
    ComponentSpec {
        name: "Link",
        module: "link",
        look: "Radix Themes Link",
        responsive: Responsive::None,
        features: &[
            f("<a href>", ALWAYS),
            f("text-underline-offset", b("87", "70", "12.1")),
            f("target=\"_blank\"", ALWAYS),
        ],
        fallback: "none needed",
        needs_js: NeedsJs::No,
    },
    ComponentSpec {
        name: "Kbd",
        module: "kbd",
        look: "Radix Themes Kbd",
        responsive: Responsive::None,
        features: &[f("<kbd>", ALWAYS), f("box-shadow", b("10", "4", "5.1"))],
        fallback: "none needed",
        needs_js: NeedsJs::No,
    },
    ComponentSpec {
        name: "Code",
        module: "code",
        look: "Radix Themes Code, shadcn/ui docs code block",
        responsive: Responsive::Content,
        features: &[
            f("<pre>", ALWAYS),
            f("overflow-x: auto", ALWAYS),
            f("tab-size", b("21", "91", "7")),
            f("navigator.clipboard", b("66", "63", "13.1")),
        ],
        fallback: "select the text: the copy button is hidden until the script shows it",
        needs_js: NeedsJs::Partial(
            "the copy button needs script; without it the code is selected by hand",
        ),
    },
    ComponentSpec {
        name: "Blockquote",
        module: "blockquote",
        look: "Radix Themes Blockquote",
        responsive: Responsive::None,
        features: &[
            f("<figure>", ALWAYS),
            f("border-inline-start", b("87", "66", "14.1")),
        ],
        fallback: "none needed",
        needs_js: NeedsJs::No,
    },
    ComponentSpec {
        name: "Prose",
        module: "prose",
        look: "shadcn/ui Typography",
        responsive: Responsive::Content,
        features: &[
            f(":where()", b("88", "78", "14")),
            f("text-wrap: pretty", b("117", "no", "26")),
        ],
        fallback: "greedy line breaks without text-wrap: pretty",
        needs_js: NeedsJs::No,
    },
    ComponentSpec {
        name: "Container",
        module: "container",
        look: "Radix Themes Container",
        responsive: Responsive::Content,
        features: &[f("max-width", ALWAYS), f("min()", b("79", "75", "11.1"))],
        fallback: "none needed",
        needs_js: NeedsJs::No,
    },
    ComponentSpec {
        name: "Section",
        module: "section",
        look: "Radix Themes Section",
        responsive: Responsive::None,
        features: &[
            f("<section>", ALWAYS),
            f("padding-block", b("87", "66", "14.1")),
        ],
        fallback: "none needed",
        needs_js: NeedsJs::No,
    },
    ComponentSpec {
        name: "Inset",
        module: "inset",
        look: "Radix Themes Inset",
        responsive: Responsive::None,
        features: &[f("overflow: clip", b("90", "81", "16"))],
        fallback: "overflow: hidden cuts the same corners",
        needs_js: NeedsJs::No,
    },
    ComponentSpec {
        name: "Aspect ratio",
        module: "aspect_ratio",
        look: "Radix Themes AspectRatio",
        responsive: Responsive::Content,
        features: &[
            f("aspect-ratio", b("88", "89", "15")),
            f("object-fit: cover", b("32", "36", "10")),
        ],
        fallback: "the box takes its content's height",
        needs_js: NeedsJs::No,
    },
    ComponentSpec {
        name: "Scroll area",
        module: "scroll_area",
        look: "Radix Themes ScrollArea",
        responsive: Responsive::Content,
        features: &[
            f("scrollbar-gutter: stable", b("94", "97", "18.2")),
            f("scrollbar-width", b("121", "64", "18.2")),
            f("scroll-state()", b("133", "no", "no")),
        ],
        fallback: "no edge shadows without scroll-state(): the scrollbar alone shows there is more",
        needs_js: NeedsJs::No,
    },
    ComponentSpec {
        name: "Center",
        module: "center",
        look: "Radix Themes Flex align=center justify=center",
        responsive: Responsive::Content,
        features: &[f("place-items: center", b("59", "45", "11"))],
        fallback: "none needed",
        needs_js: NeedsJs::No,
    },
    ComponentSpec {
        name: "Spacer",
        module: "spacer",
        look: "Radix Themes Box flexGrow=1",
        responsive: Responsive::Content,
        features: &[f("flex: 1 1 auto", b("29", "28", "9"))],
        fallback: "an empty block outside a flex container",
        needs_js: NeedsJs::No,
    },
    ComponentSpec {
        name: "Spinner",
        module: "spinner",
        look: "Radix Themes Spinner",
        responsive: Responsive::None,
        features: &[
            f("@keyframes", ALWAYS),
            f("prefers-reduced-motion", b("74", "63", "10.1")),
        ],
        fallback: "none needed",
        needs_js: NeedsJs::No,
    },
    ComponentSpec {
        name: "Indicator",
        module: "indicator",
        look: "Origin UI notification badge",
        responsive: Responsive::None,
        features: &[f("inset-inline-end", b("87", "63", "14.1")), TRANSLATE],
        fallback: "none needed",
        needs_js: NeedsJs::No,
    },
    ComponentSpec {
        name: "Banner",
        module: "banner",
        look: "Origin UI Banner",
        responsive: Responsive::Container,
        features: &[
            f("<aside>", ALWAYS),
            COOKIE,
            f("<form method=\"post\">", ALWAYS),
        ],
        fallback: "none needed",
        needs_js: NeedsJs::No,
    },
    ComponentSpec {
        name: "Popover",
        module: "popover_card",
        look: "Radix Themes Popover",
        responsive: Responsive::Content,
        features: &[
            f("popover", b("114", "125", "17")),
            f("anchor-name", b("125", "147", "26")),
            f("position-try-fallbacks", b("128", "147", "26")),
            f("@starting-style", b("117", "129", "17.5")),
        ],
        fallback: "centred in the viewport without anchor positioning; a <details> disclosure without popover",
        needs_js: NeedsJs::No,
    },
    ComponentSpec {
        name: "Carousel",
        module: "carousel",
        look: "shadcn/ui Carousel",
        responsive: Responsive::Container,
        features: &[
            f("scroll-snap-type", b("69", "68", "11")),
            f("::scroll-button()", b("135", "no", "no")),
            f("::scroll-marker", b("135", "no", "no")),
        ],
        fallback: "fragment links to each slide's id stand in for the scroll buttons and markers",
        needs_js: NeedsJs::No,
    },
    ComponentSpec {
        name: "Pagination",
        module: "pagination",
        look: "shadcn/ui Pagination",
        responsive: Responsive::Container,
        features: &[
            f("<nav>", ALWAYS),
            f("aria-current=\"page\"", ALWAYS),
            f("rel=\"prev\"", ALWAYS),
            f("<link rel>", ALWAYS),
            f("@container", b("105", "110", "16")),
        ],
        fallback: "none needed: every page is a link",
        needs_js: NeedsJs::No,
    },
    ComponentSpec {
        name: "Steps",
        module: "steps",
        look: "Origin UI Stepper",
        responsive: Responsive::Container,
        features: &[
            f("<ol>", ALWAYS),
            f("aria-current=\"step\"", ALWAYS),
            f("@container", b("105", "110", "16")),
        ],
        fallback: "none needed: a list of links",
        needs_js: NeedsJs::No,
    },
    ComponentSpec {
        name: "Timeline",
        module: "timeline",
        look: "Origin UI Timeline",
        responsive: Responsive::Content,
        features: &[
            f("<ol>", ALWAYS),
            f("<time datetime>", b("62", "22", "7")),
            f(":has()", b("105", "121", "15.4")),
        ],
        fallback: "none needed",
        needs_js: NeedsJs::No,
    },
    ComponentSpec {
        name: "Tree",
        module: "tree",
        look: "Origin UI Tree",
        responsive: Responsive::Content,
        features: &[
            f("<details>", b("12", "49", "6")),
            f("aria-current=\"page\"", ALWAYS),
            f("--lui-tree-depth", b("49", "31", "9.1")),
        ],
        fallback: "none needed: <details> works everywhere",
        needs_js: NeedsJs::Partial(
            "arrow keys between nodes (the WAI-ARIA tree pattern) need script",
        ),
    },
    ComponentSpec {
        name: "Collapsible",
        module: "collapsible",
        look: "shadcn/ui Collapsible",
        responsive: Responsive::None,
        features: &[
            f("<details>", b("12", "49", "6")),
            DETAILS_NAME,
            DETAILS_CONTENT,
        ],
        fallback: "opens and closes at once without ::details-content",
        needs_js: NeedsJs::No,
    },
    ComponentSpec {
        name: "Hover card",
        module: "hover_card",
        look: "Radix Themes HoverCard",
        responsive: Responsive::None,
        features: &[
            f("interestfor", b("142", "no", "no")),
            f("popover=\"hint\"", b("133", "no", "no")),
            f("popovertarget", b("114", "125", "17")),
            f("position-area", b("125", "147", "26")),
        ],
        fallback: "without interestfor a click opens the card (popovertarget); without popover a <details>",
        needs_js: NeedsJs::No,
    },
    ComponentSpec {
        name: "Checkbox group",
        module: "checkbox_group",
        look: "Radix Themes CheckboxGroup and CheckboxCards",
        responsive: Responsive::Container,
        features: &[
            f("<fieldset>", ALWAYS),
            f("appearance: none", b("84", "80", "15.4")),
            f(":has()", b("105", "121", "15.4")),
        ],
        fallback: "none needed: native checkboxes; a ticked card shows no ring without :has()",
        needs_js: NeedsJs::Partial(
            "requiring at least one tick needs the server: HTML has no required for a group",
        ),
    },
    ComponentSpec {
        name: "Number",
        module: "number",
        look: "Origin UI number inputs",
        responsive: Responsive::Content,
        features: &[
            f("type=\"number\"", b("6", "29", "5.1")),
            f("formnovalidate", b("4", "4", "5")),
            f(":has()", b("105", "121", "15.4")),
        ],
        fallback: "none needed: a native number field; a stepper posts the stepped value",
        needs_js: NeedsJs::Partial(
            "stepping in place without a round trip needs the enhancement script",
        ),
    },
    ComponentSpec {
        name: "Search",
        module: "search",
        look: "Radix Themes TextField, shadcn search form",
        responsive: Responsive::Container,
        features: &[
            f("<search>", b("118", "118", "17")),
            f("type=\"search\"", b("5", "4", "5")),
            f("aria-controls", ALWAYS),
        ],
        fallback: "none needed: an unknown <search> is a block holding the same GET form",
        needs_js: NeedsJs::Partial("searching as you type needs script"),
    },
    ComponentSpec {
        name: "Rating",
        module: "rating",
        look: "Origin UI star rating",
        responsive: Responsive::Content,
        features: &[
            f("type=\"radio\"", ALWAYS),
            f(":has()", b("105", "121", "15.4")),
        ],
        fallback: "only the picked star is filled, and hovering fills nothing, without :has()",
        needs_js: NeedsJs::No,
    },
    ComponentSpec {
        name: "Tag input",
        module: "tag_input",
        look: "Origin UI tag input, shadcn Badge",
        responsive: Responsive::Content,
        features: &[
            f("formmethod", b("9", "4", "5.1")),
            f("formnovalidate", b("4", "4", "5")),
            f(":has()", b("105", "121", "15.4")),
        ],
        fallback: "none needed: Add and remove are page loads that keep the tags in the URL",
        needs_js: NeedsJs::Partial(
            "a chip on Enter or a comma, and removing one in place, need script",
        ),
    },
    ComponentSpec {
        name: "Resizable panes",
        module: "resizable",
        look: "shadcn/ui Resizable",
        responsive: Responsive::Container,
        features: &[
            f("role=\"separator\"", ALWAYS),
            f("container query", b("105", "110", "16")),
            f("setPointerCapture", b("55", "59", "13")),
        ],
        fallback: "under 30rem the panes stack and there is no divider",
        needs_js: NeedsJs::Partial(
            "the size changes a step at a time by links; dragging and the arrow keys need script",
        ),
    },
];

fn json_str(s: &str) -> String {
    format!("\"{}\"", s.replace('\\', "\\\\").replace('"', "\\\""))
}

/// The spec as pretty-printed JSON, the content of `spec/components.json`.
pub fn to_json() -> String {
    let mut out = String::from("{\n  \"components\": [\n");
    for (i, c) in SPECS.iter().enumerate() {
        out.push_str("    {\n");
        out.push_str(&format!("      \"name\": {},\n", json_str(c.name)));
        out.push_str(&format!("      \"module\": {},\n", json_str(c.module)));
        out.push_str(&format!("      \"look\": {},\n", json_str(c.look)));
        out.push_str(&format!(
            "      \"responsive\": {},\n",
            json_str(c.responsive.as_str())
        ));
        out.push_str("      \"features\": [\n");
        for (j, ft) in c.features.iter().enumerate() {
            out.push_str(&format!(
                "        {{ \"name\": {}, \"baseline\": {{ \"chrome\": {}, \"firefox\": {}, \"safari\": {} }} }}{}\n",
                json_str(ft.name),
                json_str(ft.baseline.chrome),
                json_str(ft.baseline.firefox),
                json_str(ft.baseline.safari),
                if j + 1 < c.features.len() { "," } else { "" }
            ));
        }
        out.push_str("      ],\n");
        out.push_str(&format!("      \"fallback\": {},\n", json_str(c.fallback)));
        let (needs, note) = match c.needs_js {
            NeedsJs::No => ("no", None),
            NeedsJs::Partial(n) => ("partial", Some(n)),
        };
        out.push_str(&format!("      \"needs_js\": {}", json_str(needs)));
        if let Some(n) = note {
            out.push_str(&format!(",\n      \"needs_js_note\": {}", json_str(n)));
        }
        let builders: Vec<_> = crate::props()
            .iter()
            .filter(|b| b.module == c.module)
            .collect();
        if !builders.is_empty() {
            out.push_str(",\n      \"builders\": [\n");
            for (j, b) in builders.iter().enumerate() {
                let calls: Vec<String> = b.calls.iter().map(|c| json_str(c)).collect();
                out.push_str(&format!(
                    "        {{\n          \"builder\": {},\n          \"lui\": {},\n          \"status\": {},\n          \"calls\": [{}],\n          \"props\": [",
                    json_str(b.builder),
                    json_str(&b.lui()),
                    json_str(b.status.as_str()),
                    calls.join(", ")
                ));
                for (k, p) in b.props.iter().enumerate() {
                    let kind = match p.kind {
                        crate::props::PropKind::Choice { of } => {
                            let of: Vec<String> = of.iter().map(|c| json_str(c)).collect();
                            format!(
                                "{}, \"choices\": [{}]",
                                json_str(p.kind.as_str()),
                                of.join(", ")
                            )
                        }
                        crate::props::PropKind::Modifier => {
                            let to: Vec<String> =
                                p.applies_to.iter().map(|c| json_str(c)).collect();
                            format!(
                                "{}, \"applies_to\": [{}]",
                                json_str(p.kind.as_str()),
                                to.join(", ")
                            )
                        }
                        _ => json_str(p.kind.as_str()),
                    };
                    out.push_str(&format!(
                        "\n            {{ \"name\": {}, \"kind\": {}, \"args\": {}, \"default\": {}, \"attr\": {}, \"doc\": {} }}{}",
                        json_str(p.name),
                        kind,
                        json_str(p.args),
                        json_str(p.default),
                        json_str(p.attr),
                        json_str(p.doc),
                        if k + 1 < b.props.len() { "," } else { "" }
                    ));
                }
                if !b.props.is_empty() {
                    out.push_str("\n          ");
                }
                out.push_str("],\n          \"keys\": [");
                for (k, key) in b.keys.iter().enumerate() {
                    out.push_str(&format!(
                        "\n            {{ \"keys\": {}, \"does\": {}, \"script\": {} }}{}",
                        json_str(key.keys),
                        json_str(key.does),
                        key.script,
                        if k + 1 < b.keys.len() { "," } else { "" }
                    ));
                }
                if !b.keys.is_empty() {
                    out.push_str("\n          ");
                }
                out.push_str(&format!(
                    "]\n        }}{}\n",
                    if j + 1 < builders.len() { "," } else { "" }
                ));
            }
            out.push_str("      ]");
        }
        out.push_str(&format!(
            "\n    }}{}\n",
            if i + 1 < SPECS.len() { "," } else { "" }
        ));
    }
    out.push_str("  ]\n}\n");
    out
}

/// The README feature matrix, one row per component.
pub fn markdown_table() -> String {
    let mut out = String::from(
        "| Component | Look after | Responsive by | Platform features | Chrome / Firefox / Safari | Fallback | Needs JS? |\n|---|---|---|---|---|---|---|\n",
    );
    for c in SPECS {
        let features: Vec<String> = c
            .features
            .iter()
            .map(|ft| format!("`{}`", ft.name))
            .collect();
        let versions: Vec<String> = c
            .features
            .iter()
            .map(|ft| {
                format!(
                    "{} / {} / {}",
                    ft.baseline.chrome, ft.baseline.firefox, ft.baseline.safari
                )
            })
            .collect();
        let needs = match c.needs_js {
            NeedsJs::No => "No".to_string(),
            NeedsJs::Partial(n) => format!("Partly: {n}"),
        };
        out.push_str(&format!(
            "| {} | {} | {} | {} | {} | {} | {} |\n",
            c.name,
            c.look,
            c.responsive.as_str(),
            features.join(", "),
            versions.join("; "),
            c.fallback,
            needs
        ));
    }
    out
}

/// The newest of `versions`, as written; `None` when one of them is not a version (a feature
/// the engine does not have yet).
fn newest(versions: impl Iterator<Item = &'static str>) -> Option<&'static str> {
    let mut best: Option<(f32, &'static str)> = None;
    for v in versions {
        let n: f32 = v.parse().ok()?;
        if best.is_none_or(|(b, _)| n > b) {
            best = Some((n, v));
        }
    }
    best.map(|(_, v)| v)
}

/// `docs/browsers.md`: per component, the first version of each engine that has every
/// platform feature it uses, and what a browser without them gets.
pub fn browsers_markdown() -> String {
    let mut out = String::from(BROWSERS_INTRO);
    out.push_str("| Component | Chrome | Firefox | Safari | A browser without them gets |\n|---|---|---|---|---|\n");
    for c in SPECS {
        let from = |pick: fn(&Baseline) -> &'static str| {
            newest(c.features.iter().map(|ft| pick(&ft.baseline))).unwrap_or("not yet")
        };
        out.push_str(&format!(
            "| {} | {} | {} | {} | {} |\n",
            c.name,
            from(|b| b.chrome),
            from(|b| b.firefox),
            from(|b| b.safari),
            c.fallback.replace('<', "&lt;")
        ));
    }
    out
}

/// The words above the table in `docs/browsers.md`.
const BROWSERS_INTRO: &str = "# Browser support

Generated from `loco_ui::spec::SPECS` by `cargo run -p demo -- spec write`; a test fails when
this file and the spec disagree. The README matrix has the same data feature by feature.

## What is promised

Every page works in any browser that renders HTML and submits forms: with script off, and in
a browser that has none of the features below. What a newer browser adds is behaviour on top
(a popover instead of a disclosure, an update in place instead of a reload), never the only
way to do something.

The server picks one variant per request from what the browser reported
([capabilities](caps.md)). The first view of a new visitor, and any browser that reports
nothing, gets the fallback.

## What is tested

- Firefox and Chrome, current stable, on every push: the enhancement script's behaviour,
  then axe-core on every route in light and dark, with and without the reported features.
- Both again each week on whatever version the CI image then has.
- Blitz, which has no script engine: every route renders and its layout assertions hold.
- WebKitGTK runs the same check and reports; it does not yet hold a release back, and
  Safari itself is not run. Treat the Safari column as read from the compatibility data,
  not measured.

## Per component

The version in each column is the first with every platform feature the component uses, so
from there it behaves as its demo page shows. \"not yet\" means the engine lacks one of them
and always gets the fallback in the last column.

";

#[cfg(test)]
mod tests {
    use super::*;

    /// `(module, source)` for every component file, so the header check needs no I/O.
    const SOURCES: &[(&str, &str)] = &[
        ("enhance", include_str!("enhance.rs")),
        ("layout", include_str!("layout.rs")),
        ("caps", include_str!("../../loco-ui-caps/src/lib.rs")),
        ("button", include_str!("button.rs")),
        ("input", include_str!("input.rs")),
        ("badge", include_str!("badge.rs")),
        ("card", include_str!("card.rs")),
        ("icon", include_str!("icon.rs")),
        ("avatar", include_str!("avatar.rs")),
        ("stack", include_str!("stack.rs")),
        ("cluster", include_str!("cluster.rs")),
        ("grid", include_str!("grid.rs")),
        ("split", include_str!("split.rs")),
        ("calendar", include_str!("calendar.rs")),
        ("date_picker", include_str!("date_picker.rs")),
        ("dialog", include_str!("dialog.rs")),
        ("popover", include_str!("popover.rs")),
        ("tabs", include_str!("tabs.rs")),
        ("accordion", include_str!("accordion.rs")),
        ("combobox", include_str!("combobox.rs")),
        ("pager", include_str!("pager.rs")),
        ("table", include_str!("table.rs")),
        ("paged_table", include_str!("paged_table.rs")),
        ("wizard", include_str!("wizard.rs")),
        ("form", include_str!("form.rs")),
        ("error_summary", include_str!("error_summary.rs")),
        ("counter", include_str!("counter.rs")),
        ("theme", include_str!("theme.rs")),
        ("flash", include_str!("flash.rs")),
        ("state", include_str!("state.rs")),
        ("select", include_str!("select.rs")),
        ("range", include_str!("range.rs")),
        ("color", include_str!("color.rs")),
        ("stream", include_str!("stream.rs")),
        ("upload", include_str!("upload.rs")),
        ("kanban", include_str!("kanban.rs")),
        ("sortable", include_str!("sortable.rs")),
        ("alert", include_str!("alert.rs")),
        ("progress", include_str!("progress.rs")),
        ("meter", include_str!("meter.rs")),
        ("tooltip", include_str!("tooltip.rs")),
        ("separator", include_str!("separator.rs")),
        ("toast", include_str!("toast.rs")),
        ("breadcrumbs", include_str!("breadcrumbs.rs")),
        ("skeleton", include_str!("skeleton.rs")),
        ("empty_state", include_str!("empty_state.rs")),
        ("stat", include_str!("stat.rs")),
        ("chart", include_str!("chart.rs")),
        ("sidebar", include_str!("sidebar.rs")),
        ("nav_menu", include_str!("nav_menu.rs")),
        ("description_list", include_str!("description_list.rs")),
        ("toggle_group", include_str!("toggle_group.rs")),
        ("context_menu", include_str!("context_menu.rs")),
        ("input_otp", include_str!("input_otp.rs")),
        ("drawer", include_str!("drawer.rs")),
        ("palette", include_str!("palette.rs")),
        ("marquee", include_str!("marquee.rs")),
        ("heading", include_str!("heading.rs")),
        ("text", include_str!("text.rs")),
        ("link", include_str!("link.rs")),
        ("kbd", include_str!("kbd.rs")),
        ("code", include_str!("code.rs")),
        ("blockquote", include_str!("blockquote.rs")),
        ("prose", include_str!("prose.rs")),
        ("container", include_str!("container.rs")),
        ("section", include_str!("section.rs")),
        ("inset", include_str!("inset.rs")),
        ("aspect_ratio", include_str!("aspect_ratio.rs")),
        ("scroll_area", include_str!("scroll_area.rs")),
        ("center", include_str!("center.rs")),
        ("spacer", include_str!("spacer.rs")),
        ("spinner", include_str!("spinner.rs")),
        ("indicator", include_str!("indicator.rs")),
        ("banner", include_str!("banner.rs")),
        ("popover_card", include_str!("popover_card.rs")),
        ("carousel", include_str!("carousel.rs")),
        ("pagination", include_str!("pagination.rs")),
        ("steps", include_str!("steps.rs")),
        ("timeline", include_str!("timeline.rs")),
        ("tree", include_str!("tree.rs")),
        ("collapsible", include_str!("collapsible.rs")),
        ("hover_card", include_str!("hover_card.rs")),
        ("checkbox_group", include_str!("checkbox_group.rs")),
        ("number", include_str!("number.rs")),
        ("search", include_str!("search.rs")),
        ("rating", include_str!("rating.rs")),
        ("tag_input", include_str!("tag_input.rs")),
        ("resizable", include_str!("resizable.rs")),
    ];

    fn header(source: &str) -> String {
        source
            .lines()
            .take_while(|l| l.starts_with("//!"))
            .collect::<Vec<_>>()
            .join("\n")
    }

    #[test]
    fn every_component_has_a_spec_and_every_spec_a_file() {
        let modules: Vec<&str> = SPECS.iter().map(|c| c.module).collect();
        let files: Vec<&str> = SOURCES.iter().map(|(m, _)| *m).collect();
        assert_eq!(modules, files, "spec order and file list must match");
    }

    #[test]
    fn responsive_matches_the_css() {
        for c in SPECS {
            let (_, source) = SOURCES.iter().find(|(m, _)| *m == c.module).unwrap();
            let css = source.split("pub const CSS").nth(1).unwrap_or("");
            // A scroll-state() query answers to scrolling, not to the width.
            let container = css
                .split("@container")
                .skip(1)
                .any(|q| !q.trim_start().starts_with("scroll-state("));
            let viewport = css
                .split("@media")
                .skip(1)
                .any(|q| q.split('{').next().is_some_and(|q| q.contains("width")));
            let says = match c.responsive {
                Responsive::Container => container,
                Responsive::Viewport => viewport,
                Responsive::Content => !container && !viewport,
                Responsive::None => !container && !viewport,
            };
            assert!(
                says,
                "{}: the spec says {:?}, the CSS disagrees",
                c.module, c.responsive
            );
        }
    }

    #[test]
    fn doc_headers_match_the_spec() {
        for c in SPECS {
            let (_, source) = SOURCES.iter().find(|(m, _)| *m == c.module).unwrap();
            let head = header(source);
            assert!(
                head.contains("**Platform features:**"),
                "{}: no Platform features line",
                c.module
            );
            assert!(
                head.contains("**Fallback:**"),
                "{}: no Fallback line",
                c.module
            );
            if !["enhance", "layout", "caps", "state"].contains(&c.module) {
                assert!(
                    head.contains("**What it does not do without script:**"),
                    "{}: no \"What it does not do without script\" paragraph",
                    c.module
                );
            }
            assert!(head.contains("```rust"), "{}: no usage example", c.module);
            for ft in c.features {
                assert!(
                    head.contains(ft.name),
                    "{}: header does not mention `{}`",
                    c.module,
                    ft.name
                );
            }
            for browser in c
                .features
                .iter()
                .flat_map(|ft| [ft.baseline.chrome, ft.baseline.firefox, ft.baseline.safari])
            {
                assert!(
                    browser == "no" || browser.parse::<f32>().is_ok(),
                    "{}: bad version {browser}",
                    c.module
                );
            }
        }
    }

    #[test]
    fn json_file_is_generated_from_this_spec() {
        let on_disk = include_str!("../../spec/components.json");
        assert_eq!(on_disk, to_json(), "run `cargo run -p demo -- spec write`");
    }

    #[test]
    fn browsers_page_is_generated_from_this_spec() {
        let on_disk = include_str!("../../docs/browsers.md");
        assert_eq!(
            on_disk,
            browsers_markdown(),
            "run `cargo run -p demo -- spec write`"
        );
    }

    #[test]
    fn readme_matrix_is_generated_from_this_spec() {
        let readme = include_str!("../../README.md");
        let start = readme
            .find("<!-- matrix:start -->")
            .expect("README matrix start marker");
        let end = readme
            .find("<!-- matrix:end -->")
            .expect("README matrix end marker");
        let section = &readme[start + "<!-- matrix:start -->".len()..end];
        assert_eq!(
            section.trim(),
            markdown_table().trim(),
            "run `cargo run -p demo -- spec write`"
        );
    }
}
