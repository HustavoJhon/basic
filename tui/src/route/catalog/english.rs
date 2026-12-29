//! Ruta de inglés.

use crate::route::Stage::{Advanced, Basic, Fundamentals, Intermediate, Projects};
use crate::route::{ModuleSpec, lesson, module};

pub const MODULES: &[ModuleSpec] = &[
    module(
        "primeros-pasos",
        "Primeros pasos",
        Fundamentals,
        &[
            lesson(
                "sonidos",
                "Letras y sonidos",
                "El alfabeto en inglés, deletrear y los sonidos que no existen en español.",
                &["spell", "letra muda", "th"],
                &["ingles/sonidos.md"],
            )
            .lab("ingles-sonidos"),
            lesson(
                "saludos",
                "Saludos y presentaciones",
                "Saludar, presentarse, dar las gracias y despedirse.",
                &["Nice to meet you", "How are you?", "Good night"],
                &["ingles/saludos.md"],
            )
            .lab("ingles-saludos"),
            lesson(
                "pronombres",
                "Pronombres personales",
                "I, you, he, she, it, we y they: quién hace la acción.",
                &["sujeto obligatorio", "it", "you"],
                &["ingles/pronombres.md"],
            )
            .lab("ingles-pronombres"),
            lesson(
                "to-be",
                "El verbo to be",
                "Ser y estar con un solo verbo: am, is y are.",
                &["to be", "contracción", "edad con to be"],
                &["ingles/to_be.md"],
            )
            .lab("ingles-to-be"),
            lesson(
                "to-be-preguntas",
                "Preguntas y negaciones con to be",
                "Cambiar el orden para preguntar y añadir not para negar.",
                &["inversión", "not", "respuesta corta"],
                &["ingles/to_be_preguntas.md"],
            )
            .lab("ingles-to-be-preguntas"),
            lesson(
                "articulos",
                "Artículos: a, an y the",
                "Cuándo se usa cada artículo y cuándo no se usa ninguno.",
                &["a / an", "the", "sin artículo"],
                &["ingles/articulos.md"],
            )
            .lab("ingles-articulos"),
            lesson(
                "plurales",
                "El plural",
                "Añadir s, cambios de escritura y los plurales irregulares.",
                &["-s / -es", "-ies", "irregular"],
                &["ingles/plurales.md"],
            )
            .lab("ingles-plurales"),
            lesson(
                "numeros",
                "Números, horas y fechas",
                "Contar, decir la hora, los días y los meses.",
                &["-teen / -ty", "half past", "ordinal"],
                &["ingles/numeros.md"],
            )
            .lab("ingles-numeros"),
            lesson(
                "demostrativos",
                "This, that, these, those",
                "Señalar lo que está cerca y lo que está lejos.",
                &["this / these", "that / those", "one / ones"],
                &["ingles/demostrativos.md"],
            )
            .lab("ingles-demostrativos"),
        ],
    ),
    module(
        "basico",
        "Frases de cada día",
        Basic,
        &[
            lesson(
                "presente-simple",
                "Presente simple",
                "Rutinas, gustos y hechos: I work, she works.",
                &["tercera persona", "rutina", "do / does"],
                &["ingles/presente_simple.md"],
            )
            .lab("ingles-presente-simple"),
            lesson(
                "do-does",
                "Preguntas y negaciones con do y does",
                "El auxiliar que hace falta para preguntar y negar.",
                &["auxiliar", "don't / doesn't", "verbo base"],
                &["ingles/do_does.md"],
            )
            .lab("ingles-do-does"),
            lesson(
                "preguntas-wh",
                "Preguntas con what, where, when...",
                "Pedir información con palabras interrogativas.",
                &["wh-", "orden", "how + adjetivo"],
                &["ingles/preguntas_wh.md"],
            )
            .lab("ingles-preguntas-wh"),
            lesson(
                "posesivos",
                "Posesivos: my, mine y 's",
                "De quién es algo.",
                &["my, your, his...", "'s", "mine, yours..."],
                &["ingles/posesivos.md"],
            )
            .lab("ingles-posesivos"),
            lesson(
                "adjetivos",
                "Adjetivos y descripciones",
                "Describir personas y cosas: posición, orden e intensidad.",
                &["posición", "very / really", "-ed / -ing"],
                &["ingles/adjetivos.md"],
            )
            .lab("ingles-adjetivos"),
            lesson(
                "there-is",
                "There is y there are",
                "Decir que hay algo, preguntar si lo hay y negarlo.",
                &["there is", "there are", "any"],
                &["ingles/there_is.md"],
            )
            .lab("ingles-there-is"),
            lesson(
                "lugar",
                "Preposiciones de lugar",
                "In, on, at y cómo decir dónde está algo.",
                &["in", "on", "at"],
                &["ingles/lugar.md"],
            )
            .lab("ingles-lugar"),
            lesson(
                "tiempo",
                "Preposiciones de tiempo",
                "In, on y at para decir cuándo.",
                &["at", "on", "in"],
                &["ingles/tiempo.md"],
            )
            .lab("ingles-tiempo"),
            lesson(
                "frecuencia",
                "Adverbios de frecuencia",
                "Always, usually, sometimes, never y dónde se colocan.",
                &["posición", "never", "once / twice"],
                &["ingles/frecuencia.md"],
            )
            .lab("ingles-frecuencia"),
            lesson(
                "can",
                "Can y can't",
                "Habilidad, permiso y peticiones.",
                &["verbo modal", "can", "could"],
                &["ingles/can.md"],
            )
            .lab("ingles-can"),
            lesson(
                "imperativo",
                "Órdenes, consejos y propuestas",
                "El imperativo, don't y let's.",
                &["imperativo", "don't", "let's"],
                &["ingles/imperativo.md"],
            )
            .lab("ingles-imperativo"),
            lesson(
                "cantidades",
                "Cantidades: some, any, much, many",
                "Lo que se cuenta y lo que no se cuenta.",
                &["contable", "incontable", "a lot of"],
                &["ingles/cantidades.md"],
            )
            .lab("ingles-cantidades"),
            lesson(
                "objeto",
                "Pronombres de objeto",
                "Me, him, her, them: quién recibe la acción.",
                &["objeto", "dos objetos", "each other"],
                &["ingles/objeto.md"],
            )
            .lab("ingles-objeto"),
        ],
    ),
    module(
        "tiempos",
        "Contar lo que pasa",
        Intermediate,
        &[
            lesson(
                "presente-continuo",
                "Presente continuo",
                "Lo que está pasando ahora: I am working.",
                &["to be + -ing", "ahora", "planes cercanos"],
                &["ingles/presente_continuo.md"],
            )
            .lab("ingles-presente-continuo"),
            lesson(
                "simple-continuo",
                "¿Presente simple o continuo?",
                "Elegir entre I work y I'm working.",
                &[
                    "permanente o temporal",
                    "verbos de estado",
                    "señal de tiempo",
                ],
                &["ingles/simple_continuo.md"],
            )
            .lab("ingles-simple-continuo"),
            lesson(
                "pasado-be",
                "Was y were",
                "El pasado de to be: era, estaba, fui, estuve.",
                &["was", "were", "ago"],
                &["ingles/pasado_be.md"],
            )
            .lab("ingles-pasado-be"),
            lesson(
                "pasado-simple",
                "Pasado simple: verbos regulares",
                "Acciones terminadas: -ed, did y didn't.",
                &["-ed", "did", "acción terminada"],
                &["ingles/pasado_simple.md"],
            )
            .lab("ingles-pasado-simple"),
            lesson(
                "irregulares",
                "Pasado simple: verbos irregulares",
                "Los pasados que hay que aprender: went, had, saw.",
                &["irregular", "went", "familias"],
                &["ingles/irregulares.md"],
            )
            .lab("ingles-irregulares"),
            lesson(
                "pasado-continuo",
                "Pasado continuo",
                "Lo que estaba pasando cuando ocurrió otra cosa.",
                &["was / were + -ing", "while", "when"],
                &["ingles/pasado_continuo.md"],
            )
            .lab("ingles-pasado-continuo"),
            lesson(
                "futuro",
                "El futuro: will y going to",
                "Decidir, planear y predecir.",
                &["will", "going to", "won't"],
                &["ingles/futuro.md"],
            )
            .lab("ingles-futuro"),
            lesson(
                "comparativos",
                "Comparativos",
                "Más que, menos que y tan como.",
                &["-er than", "more ... than", "as ... as"],
                &["ingles/comparativos.md"],
            )
            .lab("ingles-comparativos"),
            lesson(
                "superlativos",
                "Superlativos",
                "El más, el mejor y el peor.",
                &["the -est", "the most", "in / of"],
                &["ingles/superlativos.md"],
            )
            .lab("ingles-superlativos"),
            lesson(
                "obligacion",
                "Must, have to y should",
                "Obligaciones, prohibiciones y consejos.",
                &["have to", "mustn't", "should"],
                &["ingles/obligacion.md"],
            )
            .lab("ingles-obligacion"),
            lesson(
                "gerundio-infinitivo",
                "¿To do o doing?",
                "Qué forma lleva el segundo verbo.",
                &["-ing", "to + verbo", "verbo como sujeto"],
                &["ingles/gerundio_infinitivo.md"],
            )
            .lab("ingles-gerundio-infinitivo"),
        ],
    ),
    module(
        "intermedio",
        "Expresar más",
        Intermediate,
        &[
            lesson(
                "presente-perfecto",
                "Presente perfecto",
                "Experiencias y resultados: I have done.",
                &["have + participio", "ever / never", "already / yet / just"],
                &["ingles/presente_perfecto.md"],
            )
            .lab("ingles-presente-perfecto"),
            lesson(
                "perfecto-o-pasado",
                "¿Perfecto o pasado?",
                "Elegir entre I have done y I did.",
                &["momento terminado", "tiempo abierto", "detalles"],
                &["ingles/perfecto_o_pasado.md"],
            )
            .lab("ingles-perfecto-o-pasado"),
            lesson(
                "for-since",
                "For, since y how long",
                "Lo que empezó en el pasado y sigue.",
                &["for", "since", "perfecto continuo"],
                &["ingles/for_since.md"],
            )
            .lab("ingles-for-since"),
            lesson(
                "condicional-1",
                "Condicionales reales",
                "Si pasa esto, pasará aquello.",
                &["condicional cero", "primer condicional", "unless"],
                &["ingles/condicional_1.md"],
            )
            .lab("ingles-condicional-1"),
            lesson(
                "condicional-2",
                "Condicionales imaginarios",
                "Si tuviera, haría: el segundo condicional.",
                &["if + pasado", "would", "if I were you"],
                &["ingles/condicional_2.md"],
            )
            .lab("ingles-condicional-2"),
            lesson(
                "phrasal-verbs",
                "Phrasal verbs",
                "Verbos que cambian de significado con una partícula.",
                &["phrasal verb", "separable", "pronombre en medio"],
                &["ingles/phrasal_verbs.md"],
            )
            .lab("ingles-phrasal-verbs"),
            lesson(
                "conectores",
                "Conectores",
                "Unir ideas: because, so, although, however.",
                &["however", "although", "so"],
                &["ingles/conectores.md"],
            )
            .lab("ingles-conectores"),
            lesson(
                "relativos",
                "Oraciones con who, which y that",
                "Dar más información sobre alguien o algo.",
                &["who", "which", "that"],
                &["ingles/relativos.md"],
            )
            .lab("ingles-relativos"),
            lesson(
                "used-to",
                "Used to y be used to",
                "Lo que solías hacer y a lo que estás acostumbrado.",
                &["used to", "be used to", "get used to"],
                &["ingles/used_to.md"],
            )
            .lab("ingles-used-to"),
            lesson(
                "posibilidad",
                "May, might, could y must",
                "Decir cuán seguro estás de algo.",
                &["might / may", "must be", "can't be"],
                &["ingles/posibilidad.md"],
            )
            .lab("ingles-posibilidad"),
        ],
    ),
    module(
        "avanzado",
        "Avanzado",
        Advanced,
        &[
            lesson(
                "pasado-perfecto",
                "Pasado perfecto",
                "Lo que ya había ocurrido antes.",
                &["had + participio", "anterior a otro pasado", "by the time"],
                &["ingles/pasado_perfecto.md"],
            )
            .lab("ingles-pasado-perfecto"),
            lesson(
                "condicional-3",
                "Lo que habría pasado",
                "El tercer condicional y los arrepentimientos.",
                &[
                    "if + had + participio",
                    "would have + participio",
                    "wish + had",
                ],
                &["ingles/condicional_3.md"],
            )
            .lab("ingles-condicional-3"),
            lesson(
                "pasiva",
                "La voz pasiva",
                "Cuando importa más lo que pasó que quién lo hizo.",
                &["to be + participio", "by", "«se» impersonal"],
                &["ingles/pasiva.md"],
            )
            .lab("ingles-pasiva"),
            lesson(
                "estilo-indirecto",
                "Contar lo que alguien dijo",
                "Estilo indirecto: he said that...",
                &["un paso atrás", "if", "told"],
                &["ingles/estilo_indirecto.md"],
            )
            .lab("ingles-estilo-indirecto"),
            lesson(
                "falsos-amigos",
                "Falsos amigos",
                "Palabras que se parecen al español y significan otra cosa.",
                &["falso amigo", "actually", "make / do"],
                &["ingles/falsos_amigos.md"],
            )
            .lab("ingles-falsos-amigos"),
        ],
    ),
    module(
        "programadores",
        "Inglés para programadores",
        Projects,
        &[
            lesson(
                "vocabulario-tecnico",
                "Vocabulario técnico",
                "Las palabras que aparecen en el código y en las herramientas.",
                &["issue", "deprecated", "to deploy"],
                &["ingles/vocabulario_tecnico.md"],
            )
            .lab("ingles-vocabulario-tecnico"),
            lesson(
                "leer-errores",
                "Leer errores y documentación",
                "Entender un mensaje de error y las instrucciones de una guía.",
                &["must / should / may", "unable to", "such as"],
                &["ingles/leer_errores.md"],
            )
            .lab("ingles-leer-errores"),
            lesson(
                "escribir-equipo",
                "Commits, issues y mensajes",
                "Escribir en inglés a tu equipo, corto y claro.",
                &["imperativo en commits", "steps to reproduce", "LGTM"],
                &["ingles/escribir_equipo.md"],
            )
            .lab("ingles-escribir-equipo"),
            lesson(
                "reuniones",
                "Hablar en una reunión",
                "La reunión diaria, dar tu opinión y pedir que repitan.",
                &["stand-up", "blocked", "on the same page"],
                &["ingles/reuniones.md"],
            )
            .lab("ingles-reuniones"),
            lesson(
                "entrevista",
                "Una entrevista de trabajo",
                "Presentarte, contar un proyecto y responder con ejemplos.",
                &["Tell me about yourself", "STAR", "strength / weakness"],
                &["ingles/entrevista.md"],
            )
            .lab("ingles-entrevista"),
        ],
    ),
];
