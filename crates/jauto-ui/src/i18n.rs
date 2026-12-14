use serde::{Deserialize, Serialize};

#[derive(Default, Debug, Copy, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Language {
    Es,
    #[default]
    En,
}

macro_rules! catalog {
    ($($key:ident => $en:literal, $es:literal;)*) => {
        #[derive(Clone, Copy, PartialEq, Eq, Debug)]
        pub enum Text { $($key,)* }
        impl Language {
            pub fn t(self, key: Text) -> &'static str {
                let pair = match key { $(Text::$key => ($en, $es),)* };
                match self { Self::En => pair.0, Self::Es => pair.1 }
            }
        }
        #[test]
        fn complete_catalog() {
            $(for lang in [Language::En,Language::Es] {assert!(!lang.t(Text::$key).trim().is_empty());})*
        }
    }
}

catalog! {
    Home => "Jauto home", "Inicio de Jauto";
    Title => "Create new", "Crear nuevo";
    Intro => "Design and simulate automata", "Diseñá y simulá autómatas";
    Fa => "Finite automaton", "Autómata finito";
    FaInfo => "DFA and NFA with ε transitions", "AFD y AFN con transiciones ε";
    Pda => "Pushdown automaton", "Autómata de pila";
    PdaInfo => "Explore languages with a stack", "Explorá lenguajes con una pila";
    Tm => "Turing machine", "Máquina de Turing";
    TmInfo => "Read and write on 1 to 8 tapes", "Leé y escribí en 1 a 8 cintas";
    Open => "Open", "Abrir";
    OpenFile => "Open .jff file", "Abrir archivo .jff";
    Resume => "Resume current document", "Continuar documento";
    Draft => "Recovered draft", "Borrador recuperado";
    Compatible => "Compatible with JFLAP 7.1", "Compatible con JFLAP 7.1";
    File => "File", "Archivo";
    FileActions => "File actions", "Acciones de archivo";
    Edit => "Edit", "Edición";
    View => "View", "Ver";
    New => "New", "Nuevo";
    Save => "Save", "Guardar";
    SaveAs => "Save as", "Guardar como";
    Export => "Export PNG", "Exportar PNG";
    Close => "Close", "Cerrar";
    Theme => "Toggle theme", "Cambiar tema";
    Light => "Light theme", "Tema claro";
    Dark => "Dark theme", "Tema oscuro";
    Language => "Language", "Idioma";
    Unsaved => "Unsaved changes", "Cambios sin guardar";
    Question => "Save changes before continuing?", "¿Guardar cambios antes de continuar?";
    Pending => "Your current document has unsaved changes.", "Hay cambios sin guardar en el documento actual.";
    Cancel => "Cancel", "Cancelar";
    Discard => "Discard", "Descartar";
    SaveChanges => "Save changes", "Guardar cambios";
    Dismiss => "Dismiss message", "Cerrar aviso";
    Untitled => "Untitled.jff", "Sin título.jff";
    Tools => "Graph tools", "Herramientas del grafo";
    Select => "Select", "Seleccionar";
    AddState => "Add state", "Agregar estado";
    AddLink => "Add transition", "Agregar transición";
    Delete => "Delete", "Eliminar";
    Undo => "Undo", "Deshacer";
    Redo => "Redo", "Rehacer";
    Hide => "Hide inspector", "Ocultar propiedades";
    Show => "Show inspector", "Mostrar propiedades";
    Diagram => "Automaton diagram", "Diagrama del autómata";
    Canvas => "Interactive automaton. Right-click to add a state. Shift-drag connects states.", "Autómata interactivo. Clic derecho para agregar un estado. Mayús y arrastre para conectar.";
    ZoomIn => "Zoom in", "Acercar";
    ZoomOut => "Zoom out", "Alejar";
    Fit => "Fit diagram", "Ajustar al diagrama";
    Empty => "Add your first state", "Creá el primer estado";
    Hint => "Right-click anywhere on the canvas or use the button.", "Usá el botón o hacé clic derecho en el lienzo.";
    Help => "Gesture guide", "Guía de gestos";
    Pan => "Pan", "Desplazar";
    Zoom => "Zoom", "Zoom";
    Connect => "Connect", "Conectar";
    Drag => "Shift + drag", "Mayús + arrastre";
    Wheel => "Scroll or Space + drag", "Rueda o Espacio + arrastre";
    Pinch => "Ctrl + scroll or pinch", "Ctrl + rueda o pellizco";
    RightClick => "Right-click", "Clic derecho";
    Tap => "Choose a source, then a destination.", "Elegí el origen y luego el destino.";
    ChooseTarget => "Choose a destination", "Elegí el destino";
    Touch => "Drag the background to pan. Pinch to zoom.", "Arrastrá el fondo para desplazar. Pellizcá para ajustar el zoom.";
    Inspector => "Inspector", "Propiedades";
    State => "State", "Estado";
    States => "States", "Estados";
    Link => "Transition", "Transición";
    Links => "Transitions", "Transiciones";
    Name => "Name", "Nombre";
    Initial => "Initial state", "Estado inicial";
    Final => "Final state", "Estado final";
    Tape => "Tape", "Cinta";
    Read => "Read", "Leer";
    Write => "Write", "Escribir";
    Move => "Move (L/R/S)", "Movimiento (L/R/S)";
    Pop => "Pop", "Desapilar";
    Push => "Push", "Apilar";
    Blank => "Empty read means ε. An empty Turing symbol means blank.", "La lectura vacía representa ε. En Turing, un símbolo vacío representa un blanco.";
    Apply => "Apply changes", "Aplicar cambios";
    Remove => "Delete selected", "Eliminar selección";
    SelectHint => "Select a state or a transition to edit it.", "Seleccioná un estado o una transición para editar sus propiedades.";
    TapeCount => "Number of tapes", "Cantidad de cintas";
    Accessible => "Accessible graph editor", "Editor accesible del grafo";
    CreateState => "Create state", "Crear estado";
    CreateLink => "Create transition", "Crear transición";
    From => "From", "Desde";
    To => "To", "Hasta";
    Source => "Transition source", "Origen de la transición";
    Target => "Transition target", "Destino de la transición";
    Choose => "Choose state", "Elegir estado";
    Conversions => "Conversions", "Conversiones";
    ConvertTitle => "Regular language conversions", "Conversiones de lenguajes regulares";
    ConvertHint => "Every conversion can be undone.", "Podés deshacer cualquier conversión.";
    Regex => "Regular expression", "Expresión regular";
    Syntax => "JFLAP syntax uses + for union, * for repetition and ! for epsilon.", "La sintaxis de JFLAP usa + para unión, * para repetición y ! para épsilon.";
    Minimize => "Minimize DFA", "Minimizar AFD";
    Determinize => "NFA → DFA", "AFN → AFD";
    ToRegex => "FA → regex", "AF → expresión";
    ToNfa => "Regex → NFA", "Expresión → AFN";
    CloseConversion => "Close conversion", "Cerrar conversión";
    Simulation => "Simulation", "Simulación";
    Mode => "Simulation mode", "Modo de simulación";
    Single => "Single input", "Individual";
    Batch => "Batch testing", "Por lotes";
    BatchInfo => "One word per line. An empty line is ε.", "Una palabra por línea. Una línea vacía representa ε.";
    Inputs => "Batch inputs", "Entradas del lote";
    RunBatch => "Run batch", "Ejecutar lote";
    Results => "Batch results", "Resultados del lote";
    Input => "Input", "Entrada";
    Outcome => "Outcome", "Resultado";
    Reason => "Reason", "Motivo";
    String => "Input string", "Cadena de entrada";
    Speed => "Playback speed", "Velocidad de reproducción";
    Fast => "Fast", "Rápida";
    Medium => "Medium", "Media";
    Normal => "Normal", "Normal";
    Slow => "Slow", "Lenta";
    Reset => "Reset", "Reiniciar";
    Previous => "Previous", "Anterior";
    Next => "Next step", "Paso siguiente";
    Play => "Play", "Reproducir";
    Pause => "Pause", "Pausar";
    Stop => "Stop", "Detener";
    Frame => "Frame", "Paso";
    Remaining => "Remaining", "Restante";
    Stack => "Stack", "Pila";
    StackOrder => "Stack (bottom → top)", "Pila (base → cima)";
    Path => "Accepting path", "Camino de aceptación";
    Idle => "idle", "en espera";
    Accepted => "accepted", "aceptada";
    Rejected => "rejected", "rechazada";
    Invalid => "invalid", "inválida";
    Running => "running", "en curso";
    Halted => "halted", "detenida";
    Canceled => "canceled", "cancelada";
    StepLimit => "step-limit", "límite de pasos";
    ConfigLimit => "configuration-limit", "límite de configuraciones";
    Incomplete => "incomplete", "incompleta";
    Changes => "The machine changed. Restart the simulation.", "El autómata cambió. Reiniciá la simulación.";
    BatchChanges => "The machine changed. Restart batch testing.", "El autómata cambió. Reiniciá el lote.";
    Limit => "Replay history reached the 10,000-step limit", "Se alcanzó el límite de 10.000 pasos";
    NoInitial => "No initial state defined", "Falta definir el estado inicial";
    ManyInitial => "Multiple initial states defined", "Hay varios estados iniciales";
    Missing => "No initial state found; set one before simulation", "Falta el estado inicial. Elegí uno antes de simular.";
    Endpoints => "Choose valid source and target states", "Elegí estados de origen y destino válidos";
    Coordinates => "State coordinates must be finite numbers", "Completá X e Y con números válidos.";
    NoStart => "Cannot determinize an automaton without an initial state", "Elegí un estado inicial antes de convertir a AFD.";
    RegexStart => "FA-to-RE conversion requires exactly one initial state", "La conversión a expresión requiere un único estado inicial.";
    Expression => "Expected an expression", "Se esperaba una expresión";
    Closing => "Missing closing parenthesis", "Falta cerrar el paréntesis";
    Escaped => "Missing escaped symbol", "Falta el símbolo de escape";
    Error => "Could not complete the operation", "No se pudo completar la operación";
}

impl Language {
    pub fn from_tag(tag: &str) -> Self {
        if tag
            .split(['-', '_'])
            .next()
            .is_some_and(|s| s.eq_ignore_ascii_case("es"))
        {
            Self::Es
        } else {
            Self::En
        }
    }
    pub fn code(self) -> &'static str {
        match self {
            Self::Es => "es",
            Self::En => "en",
        }
    }
    pub fn counts(self, n: usize, edges: usize) -> String {
        let states = if n == 1 { Text::State } else { Text::States };
        let links = if edges == 1 { Text::Link } else { Text::Links };
        format!(
            "{n} {} · {edges} {}",
            self.t(states).to_lowercase(),
            self.t(links).to_lowercase()
        )
    }
    pub fn message(self, message: &str) -> String {
        use Text::*;
        for key in [
            Idle,
            Accepted,
            Rejected,
            Invalid,
            Running,
            Halted,
            Canceled,
            StepLimit,
            ConfigLimit,
            Incomplete,
            Changes,
            BatchChanges,
            Limit,
            NoInitial,
            ManyInitial,
            Missing,
            Endpoints,
            Coordinates,
            NoStart,
            RegexStart,
            Expression,
            Closing,
            Escaped,
        ] {
            if message == Self::En.t(key) {
                return self.t(key).into();
            }
        }
        if self == Self::Es {
            if let Some((reason, n)) = message.rsplit_once(" at position ")
                && n.parse::<usize>().is_ok()
            {
                return format!("{} en la posición {n}", self.message(reason));
            }
            if let Some(symbol) = message.strip_prefix("Unexpected ") {
                return format!("Símbolo inesperado {symbol}");
            }
        }
        message.to_owned()
    }
}
#[test]
fn locale_and_plural_forms() {
    assert_eq!(
        Language::from_tag("es-AR").counts(1, 2),
        "1 estado · 2 transiciones"
    );
    assert_eq!(
        Language::from_tag("de").counts(0, 1),
        "0 states · 1 transition"
    );
    assert_eq!(Language::Es.message("accepted"), "aceptada");
}
