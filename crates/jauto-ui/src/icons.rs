use dioxus::prelude::*;

/// A single stroke weight keeps the diagram and toolbar symbols legible at 16–24 px.
#[derive(Clone, Copy, PartialEq)]
pub enum Glyph {
    Graph,
    Stack,
    Tape,
    Folder,
    Arrow,
    Sun,
    Moon,
    Globe,
    Save,
    Down,
    Export,
    Select,
    State,
    Link,
    Delete,
    Undo,
    Redo,
    Panel,
    Convert,
    Close,
    Plus,
    Minus,
    Fit,
    Help,
    Play,
    Pause,
    Stop,
    Reset,
    Previous,
    Next,
    Check,
    List,
    Up,
    Alert,
}
#[component]
pub fn Icon(icon: Glyph) -> Element {
    use Glyph::*;
    let path = match icon {
        Graph => {
            "M8 6a3 3 0 1 1-6 0 3 3 0 1 1 6 0M22 6a3 3 0 1 1-6 0 3 3 0 1 1 6 0M15 18a3 3 0 1 1-6 0 3 3 0 1 1 6 0M8 6h8M6.5 9l4 6M17.5 9l-4 6"
        }
        Stack => "M2 7l10-5 10 5-10 5zM2 12l10 5 10-5M2 17l10 5 10-5",
        Tape => "M2 6h20v11H2zM8 6v11M16 6v11M10 21h4M12 2v2",
        Folder => "M3 19V5a1 1 0 0 1 1-1h5l2 3h8a1 1 0 0 1 1 1v2M3 19l3-9h17l-3 9H3Z",
        Arrow => "M4 12h16m-6-6 6 6-6 6",
        Sun => {
            "M17 12a5 5 0 1 1-10 0 5 5 0 1 1 10 0M12 1v2m0 18v2M1 12h2m18 0h2M4 4l1.5 1.5M18.5 18.5 20 20M4 20l1.5-1.5M18.5 5.5 20 4"
        }
        Moon => "M20.5 14.5A9 9 0 0 1 9.5 3.5a9 9 0 1 0 11 11Z",
        Globe => {
            "M22 12a10 10 0 1 1-20 0 10 10 0 1 1 20 0M2 12h20M12 2c-6 5-6 15 0 20 6-5 6-15 0-20Z"
        }
        Save => "M3 3h14l4 4v14H3zM7 21v-8h10v8M8 3v5h7V3",
        Down => "M6 9l6 6 6-6",
        Up => "M6 15l6-6 6 6",
        Export => "M12 15V2M7 7l5-5 5 5M4 14v6h16v-6",
        Select => "M4 3l16 9-7 1 4 7-3 1-4-7-5 5Z",
        State => "M21 12a9 9 0 1 1-18 0 9 9 0 1 1 18 0",
        Link => "M3 18Q5 4 20 6M15 2l5 4-4 5M5 19a2 2 0 1 1-4 0 2 2 0 1 1 4 0",
        Delete => "M3 6h18M9 6V3h6v3M6 6l1 15h10l1-15M10 10v7m4-7v7",
        Undo => "M9 4 3 10l6 6M3 10h11q7 0 7 9",
        Redo => "M15 4l6 6-6 6M21 10H10q-7 0-7 9",
        Panel => "M3 4h18v16H3zM14 4v16",
        Convert => "M3 7h17l-4-4M21 17H4l4 4",
        Close => "M6 6l12 12M6 18 18 6",
        Plus => "M5 12h14M12 5v14",
        Minus => "M5 12h14",
        Fit => "M3 9V3h6m6 0h6v6M3 15v6h6m6 0h6v-6M9 9h6v6H9z",
        Help => "M22 12a10 10 0 1 1-20 0 10 10 0 1 1 20 0M9 9a3 3 0 1 1 4 3q-1 .5-1 2M12 17v.2",
        Play => "M6 3v18l14-9Z",
        Pause => "M8 5v14M16 5v14",
        Stop => "M5 5h14v14H5z",
        Reset => "M3 4v6h6M3 10a9 9 0 1 1 2 8",
        Previous => "M6 5v14M18 5 7 12l11 7Z",
        Next => "M18 5v14M6 5l11 7-11 7Z",
        Check => "M4 12l5 5L20 6",
        List => "M8 5h13M8 12h13M8 19h13M3 5h.1M3 12h.1M3 19h.1",
        Alert => "M12 3 2 21h20ZM12 9v5m0 3v.2",
    };
    rsx! {
        svg {
            class: "icon",
            width: "18",
            height: "18",
            view_box: "0 0 24 24",
            fill: "none",
            stroke: "currentColor",
            stroke_width: "1.8",
            stroke_linecap: "round",
            stroke_linejoin: "round",
            "aria-hidden": "true",
            path { d: path }
        }
    }
}
