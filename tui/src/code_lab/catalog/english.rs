//! Conceptos de inglés, con su cuestionario.
//!
//! No hay ejercicios de Code Lab: las frases de cada lección se practican
//! escribiendo, y están en la ruta.

use super::{CatalogSeed, LanguageSeed, LessonSeed, PathSeed, QuestionSeed};

const CONCEPTS: &str = "ingles-conceptos";

/// Catálogo de inglés.
pub fn english_catalog() -> CatalogSeed {
    CatalogSeed {
        language: LanguageSeed {
            code: "ingles",
            name: "Inglés",
            sdk_command: "",
        },
        paths: &[PathSeed {
            slug: CONCEPTS,
            title: "Conceptos de inglés",
            description: "Las ideas de cada lección y un cuestionario breve.",
            level: 1,
        }],
        lessons: LESSONS,
        exercises: &[],
    }
}

const LESSONS: &[LessonSeed] = &[
    LessonSeed {
        path_slug: CONCEPTS,
        slug: "ingles-sonidos",
        title: "Letras y sonidos",
        summary: "El alfabeto en inglés, deletrear y los sonidos que no existen en español.",
        content_md: r#"# Letras y sonidos

El alfabeto en inglés, deletrear y los sonidos que no existen en español.

## Conceptos

- **spell**: deletrear una palabra, letra por letra.
- **letra muda**: letra que se escribe pero no se pronuncia, como la k de `know`.
- **th**: sonido con la lengua entre los dientes, como en `think` o en `this`.

La explicación completa, con ejemplos, está en el documento de la lección.
"#,
        concepts: &["spell", "letra muda", "th"],
        order_index: 1,
        estimated_minutes: 5,
        questions: &[
            QuestionSeed {
                prompt: "¿Cómo suena la letra `I` en inglés?",
                options: &["«ai»", "«i»", "«ei»"],
                correct_index: 0,
                explanation: "La que suena «i» es la `E`, y «ei» es la `A`.",
            },
            QuestionSeed {
                prompt: "¿Qué letra no se pronuncia en `know`?",
                options: &["La n", "La o", "La k"],
                correct_index: 2,
                explanation: "En el grupo `kn` al principio de palabra la k es muda.",
            },
            QuestionSeed {
                prompt: "¿Cuál es el error típico al decir `Spain`?",
                options: &[
                    "Aspirar la s",
                    "Añadir una e al principio",
                    "Pronunciar la n",
                ],
                correct_index: 1,
                explanation: "La palabra empieza directamente con el sonido de la s.",
            },
        ],
    },
    LessonSeed {
        path_slug: CONCEPTS,
        slug: "ingles-saludos",
        title: "Saludos y presentaciones",
        summary: "Saludar, presentarse, dar las gracias y despedirse.",
        content_md: r#"# Saludos y presentaciones

Saludar, presentarse, dar las gracias y despedirse.

## Conceptos

- **Nice to meet you**: «encantado», solo la primera vez que ves a alguien.
- **How are you?**: saludo que casi siempre se responde con algo breve y positivo.
- **Good night**: despedida al irse a dormir; para saludar se dice `Good evening`.

La explicación completa, con ejemplos, está en el documento de la lección.
"#,
        concepts: &["Nice to meet you", "How are you?", "Good night"],
        order_index: 2,
        estimated_minutes: 5,
        questions: &[
            QuestionSeed {
                prompt: "Llegas a una cena a las ocho. ¿Qué dices?",
                options: &["Good night", "Good evening", "Good afternoon"],
                correct_index: 1,
                explanation: "`Good night` solo se usa para despedirse.",
            },
            QuestionSeed {
                prompt: "¿Cómo respondes a `Thank you`?",
                options: &["You're welcome", "Please", "Excuse me"],
                correct_index: 0,
                explanation: "Es el equivalente de «de nada».",
            },
            QuestionSeed {
                prompt: "¿Cuándo se dice `Nice to meet you`?",
                options: &[
                    "Cada mañana",
                    "Al despedirte de un amigo",
                    "Al conocer a alguien",
                ],
                correct_index: 2,
                explanation: "La segunda vez se dice `Nice to see you`.",
            },
        ],
    },
    LessonSeed {
        path_slug: CONCEPTS,
        slug: "ingles-pronombres",
        title: "Pronombres personales",
        summary: "I, you, he, she, it, we y they: quién hace la acción.",
        content_md: r#"# Pronombres personales

I, you, he, she, it, we y they: quién hace la acción.

## Conceptos

- **sujeto obligatorio**: en inglés la frase siempre lleva sujeto, aunque en español se omita.
- **it**: «eso»; cosas, animales, el tiempo y la hora.
- **you**: vale para tú, usted, vosotros y ustedes.

La explicación completa, con ejemplos, está en el documento de la lección.
"#,
        concepts: &["sujeto obligatorio", "it", "you"],
        order_index: 3,
        estimated_minutes: 5,
        questions: &[
            QuestionSeed {
                prompt: "¿Cómo se dice «Es fácil»?",
                options: &["It is easy", "Is easy", "He is easy"],
                correct_index: 0,
                explanation: "El sujeto es obligatorio, y para una cosa es `it`.",
            },
            QuestionSeed {
                prompt: "¿Qué pronombre sustituye a `Ana and I`?",
                options: &["they", "you", "we"],
                correct_index: 2,
                explanation: "El grupo incluye a quien habla.",
            },
            QuestionSeed {
                prompt: "¿Cuál está bien escrita?",
                options: &[
                    "My sister she lives in Lima",
                    "My sister lives in Lima",
                    "Lives in Lima my sister",
                ],
                correct_index: 1,
                explanation: "El sujeto aparece una sola vez y va delante del verbo.",
            },
        ],
    },
    LessonSeed {
        path_slug: CONCEPTS,
        slug: "ingles-to-be",
        title: "El verbo to be",
        summary: "Ser y estar con un solo verbo: am, is y are.",
        content_md: r#"# El verbo to be

Ser y estar con un solo verbo: am, is y are.

## Conceptos

- **to be**: significa «ser» y también «estar».
- **contracción**: forma corta que se usa al hablar, como `I'm` o `she's`.
- **edad con to be**: en inglés se «es» de una edad, no se «tiene».

La explicación completa, con ejemplos, está en el documento de la lección.
"#,
        concepts: &["to be", "contracción", "edad con to be"],
        order_index: 4,
        estimated_minutes: 5,
        questions: &[
            QuestionSeed {
                prompt: "¿Cómo se dice «Tengo 30 años»?",
                options: &[
                    "I have 30 years",
                    "I am 30 years old",
                    "I have 30 years old",
                ],
                correct_index: 1,
                explanation: "La edad se expresa con `to be`.",
            },
            QuestionSeed {
                prompt: "¿Qué forma va con `they`?",
                options: &["are", "is", "am"],
                correct_index: 0,
                explanation: "`Are` acompaña a `you`, `we` y `they`.",
            },
            QuestionSeed {
                prompt: "¿Cuál es correcta?",
                options: &["She is nurse", "She are a nurse", "She is a nurse"],
                correct_index: 2,
                explanation: "Las profesiones en singular llevan `a` o `an`.",
            },
        ],
    },
    LessonSeed {
        path_slug: CONCEPTS,
        slug: "ingles-to-be-preguntas",
        title: "Preguntas y negaciones con to be",
        summary: "Cambiar el orden para preguntar y añadir not para negar.",
        content_md: r#"# Preguntas y negaciones con to be

Cambiar el orden para preguntar y añadir not para negar.

## Conceptos

- **inversión**: en la pregunta el verbo pasa delante del sujeto.
- **not**: niega la frase y va detrás de `am`, `is` o `are`.
- **respuesta corta**: `Yes, I am` o `No, I'm not`, en lugar de un simple sí o no.

La explicación completa, con ejemplos, está en el documento de la lección.
"#,
        concepts: &["inversión", "not", "respuesta corta"],
        order_index: 5,
        estimated_minutes: 5,
        questions: &[
            QuestionSeed {
                prompt: "Convierte en pregunta `They are late`.",
                options: &["Are they late?", "They late are?", "Do they are late?"],
                correct_index: 0,
                explanation: "Con `to be` basta con cambiar el orden.",
            },
            QuestionSeed {
                prompt: "¿Cuál es la respuesta corta correcta a `Are you ready?`",
                options: &["Yes, I'm", "Yes, I are", "Yes, I am"],
                correct_index: 2,
                explanation: "En la respuesta corta afirmativa no se contrae.",
            },
            QuestionSeed {
                prompt: "¿Cómo se niega `She is here`?",
                options: &["She no is here", "She isn't here", "She doesn't is here"],
                correct_index: 1,
                explanation: "`Not` va detrás del verbo.",
            },
        ],
    },
    LessonSeed {
        path_slug: CONCEPTS,
        slug: "ingles-articulos",
        title: "Artículos: a, an y the",
        summary: "Cuándo se usa cada artículo y cuándo no se usa ninguno.",
        content_md: r#"# Artículos: a, an y the

Cuándo se usa cada artículo y cuándo no se usa ninguno.

## Conceptos

- **a / an**: «un» o «una»; `an` va delante de un sonido de vocal.
- **the**: «el», «la», «los», «las», cuando ya se sabe de cuál se habla.
- **sin artículo**: al hablar en general, como en `I like music`.

La explicación completa, con ejemplos, está en el documento de la lección.
"#,
        concepts: &["a / an", "the", "sin artículo"],
        order_index: 6,
        estimated_minutes: 5,
        questions: &[
            QuestionSeed {
                prompt: "¿Cuál es correcta?",
                options: &["a hour", "an hour", "an university"],
                correct_index: 1,
                explanation: "La h de `hour` es muda, así que empieza con sonido de vocal.",
            },
            QuestionSeed {
                prompt: "¿Cómo se dice «Me gusta la música»?",
                options: &["I like music", "I like the music", "I like a music"],
                correct_index: 0,
                explanation: "En general, sin artículo.",
            },
            QuestionSeed {
                prompt: "¿Por qué se dice `Close the door`?",
                options: &[
                    "Porque `door` es femenino",
                    "Porque es una orden",
                    "Porque se sabe qué puerta es",
                ],
                correct_index: 2,
                explanation: "`The` señala algo ya conocido por ambos.",
            },
        ],
    },
    LessonSeed {
        path_slug: CONCEPTS,
        slug: "ingles-plurales",
        title: "El plural",
        summary: "Añadir s, cambios de escritura y los plurales irregulares.",
        content_md: r#"# El plural

Añadir s, cambios de escritura y los plurales irregulares.

## Conceptos

- **-s / -es**: terminación normal del plural.
- **-ies**: los nombres en consonante + y cambian la y por `ies`.
- **irregular**: plural con forma propia, como `children` o `people`.

La explicación completa, con ejemplos, está en el documento de la lección.
"#,
        concepts: &["-s / -es", "-ies", "irregular"],
        order_index: 7,
        estimated_minutes: 5,
        questions: &[
            QuestionSeed {
                prompt: "¿Cuál es el plural de `city`?",
                options: &["cities", "citys", "cityes"],
                correct_index: 0,
                explanation: "Consonante + y pasa a `ies`.",
            },
            QuestionSeed {
                prompt: "¿Cuál es correcta?",
                options: &[
                    "Those people is kind",
                    "Those peoples is kind",
                    "Those people are kind",
                ],
                correct_index: 2,
                explanation: "`People` ya es plural.",
            },
            QuestionSeed {
                prompt: "¿Cómo se dice «tres coches rojos»?",
                options: &["three reds cars", "three red cars", "three cars red"],
                correct_index: 1,
                explanation: "El adjetivo va delante y no cambia.",
            },
        ],
    },
    LessonSeed {
        path_slug: CONCEPTS,
        slug: "ingles-numeros",
        title: "Números, horas y fechas",
        summary: "Contar, decir la hora, los días y los meses.",
        content_md: r#"# Números, horas y fechas

Contar, decir la hora, los días y los meses.

## Conceptos

- **-teen / -ty**: `thirteen` es 13 y `thirty` es 30; cambia la sílaba fuerte.
- **half past**: y media; `quarter past` es y cuarto y `quarter to`, menos cuarto.
- **ordinal**: `first`, `second`, `third`; se usa en las fechas.

La explicación completa, con ejemplos, está en el documento de la lección.
"#,
        concepts: &["-teen / -ty", "half past", "ordinal"],
        order_index: 8,
        estimated_minutes: 5,
        questions: &[
            QuestionSeed {
                prompt: "¿Qué hora es `quarter to six`?",
                options: &["Las 6:15", "Las 5:45", "Las 6:45"],
                correct_index: 1,
                explanation: "`To` indica lo que falta para la hora.",
            },
            QuestionSeed {
                prompt: "¿Cómo se escribe 40?",
                options: &["forty", "fourty", "fourteen"],
                correct_index: 0,
                explanation: "`Four` pierde la u en `forty`.",
            },
            QuestionSeed {
                prompt: "En EE. UU., ¿qué día es `04/07`?",
                options: &["El 4 de julio", "Depende del año", "El 7 de abril"],
                correct_index: 2,
                explanation: "Allí se escribe primero el mes.",
            },
        ],
    },
    LessonSeed {
        path_slug: CONCEPTS,
        slug: "ingles-demostrativos",
        title: "This, that, these, those",
        summary: "Señalar lo que está cerca y lo que está lejos.",
        content_md: r#"# This, that, these, those

Señalar lo que está cerca y lo que está lejos.

## Conceptos

- **this / these**: cerca; singular y plural.
- **that / those**: lejos; singular y plural.
- **one / ones**: sustituyen a un nombre para no repetirlo.

La explicación completa, con ejemplos, está en el documento de la lección.
"#,
        concepts: &["this / these", "that / those", "one / ones"],
        order_index: 9,
        estimated_minutes: 5,
        questions: &[
            QuestionSeed {
                prompt: "Completa: `___ shoes over there are nice.`",
                options: &["Those", "This", "These"],
                correct_index: 0,
                explanation: "Son varios y están lejos.",
            },
            QuestionSeed {
                prompt: "¿Cómo presentas a tu amigo Leo?",
                options: &["He is Leo", "That one is Leo", "This is Leo"],
                correct_index: 2,
                explanation: "Para presentar a alguien se usa `This is`.",
            },
            QuestionSeed {
                prompt: "¿Qué sustituye `one` en `that one is cheaper`?",
                options: &[
                    "El número uno",
                    "Un nombre ya mencionado",
                    "Una persona cualquiera",
                ],
                correct_index: 1,
                explanation: "Evita repetir el nombre.",
            },
        ],
    },
    LessonSeed {
        path_slug: CONCEPTS,
        slug: "ingles-presente-simple",
        title: "Presente simple",
        summary: "Rutinas, gustos y hechos: I work, she works.",
        content_md: r#"# Presente simple

Rutinas, gustos y hechos: I work, she works.

## Conceptos

- **tercera persona**: con `he`, `she` e `it` el verbo lleva -s.
- **rutina**: acción que se repite; es el uso principal de este tiempo.
- **do / does**: verbo auxiliar para preguntar y negar, que se ve en la lección siguiente.

La explicación completa, con ejemplos, está en el documento de la lección.
"#,
        concepts: &["tercera persona", "rutina", "do / does"],
        order_index: 10,
        estimated_minutes: 5,
        questions: &[
            QuestionSeed {
                prompt: "Completa: `My sister ___ English every day.`",
                options: &["study", "studies", "studys"],
                correct_index: 1,
                explanation: "Consonante + y pasa a `ies` en tercera persona.",
            },
            QuestionSeed {
                prompt: "¿Cuál es correcta?",
                options: &["He has a car", "He haves a car", "He have a car"],
                correct_index: 0,
                explanation: "`Have` cambia a `has`.",
            },
            QuestionSeed {
                prompt: "¿Para qué se usa sobre todo el presente simple?",
                options: &[
                    "Lo que pasa ahora mismo",
                    "Planes ya decididos",
                    "Rutinas y hechos",
                ],
                correct_index: 2,
                explanation: "Lo que ocurre ahora va en presente continuo.",
            },
        ],
    },
    LessonSeed {
        path_slug: CONCEPTS,
        slug: "ingles-do-does",
        title: "Preguntas y negaciones con do y does",
        summary: "El auxiliar que hace falta para preguntar y negar.",
        content_md: r#"# Preguntas y negaciones con do y does

El auxiliar que hace falta para preguntar y negar.

## Conceptos

- **auxiliar**: verbo de apoyo que no se traduce.
- **don't / doesn't**: niegan el presente; `doesn't` va con `he`, `she`, `it`.
- **verbo base**: tras `do` o `does` el verbo va sin -s.

La explicación completa, con ejemplos, está en el documento de la lección.
"#,
        concepts: &["auxiliar", "don't / doesn't", "verbo base"],
        order_index: 11,
        estimated_minutes: 5,
        questions: &[
            QuestionSeed {
                prompt: "¿Cuál es correcta?",
                options: &[
                    "Does he play tennis?",
                    "Does he plays tennis?",
                    "Do he play tennis?",
                ],
                correct_index: 0,
                explanation: "`Does` ya lleva la marca de tercera persona.",
            },
            QuestionSeed {
                prompt: "Niega `I understand`.",
                options: &[
                    "I no understand",
                    "I'm not understand",
                    "I don't understand",
                ],
                correct_index: 2,
                explanation: "Se necesita el auxiliar `do`.",
            },
            QuestionSeed {
                prompt: "¿En qué pregunta sobra `do`?",
                options: &["Do you work here?", "Do you are tired?", "Do they know?"],
                correct_index: 1,
                explanation: "`To be` no usa auxiliar: `Are you tired?`",
            },
        ],
    },
    LessonSeed {
        path_slug: CONCEPTS,
        slug: "ingles-preguntas-wh",
        title: "Preguntas con what, where, when...",
        summary: "Pedir información con palabras interrogativas.",
        content_md: r#"# Preguntas con what, where, when...

Pedir información con palabras interrogativas.

## Conceptos

- **wh-**: grupo de palabras con las que se pide información concreta.
- **orden**: interrogativa + auxiliar + sujeto + verbo.
- **how + adjetivo**: `how old`, `how far`, `how much`: preguntar por una medida.

La explicación completa, con ejemplos, está en el documento de la lección.
"#,
        concepts: &["wh-", "orden", "how + adjetivo"],
        order_index: 12,
        estimated_minutes: 5,
        questions: &[
            QuestionSeed {
                prompt: "¿Cuál es correcta?",
                options: &["Where he works?", "Where does he work?", "Where works he?"],
                correct_index: 1,
                explanation: "Interrogativa, auxiliar, sujeto y verbo.",
            },
            QuestionSeed {
                prompt: "¿Cómo preguntas cuánto se tarda?",
                options: &[
                    "How long does it take?",
                    "How much does it take?",
                    "How far does it take?",
                ],
                correct_index: 0,
                explanation: "`How long` pregunta por la duración.",
            },
            QuestionSeed {
                prompt: "¿Por qué `Who lives here?` no lleva `does`?",
                options: &[
                    "Porque `live` es irregular",
                    "Porque es una pregunta informal",
                    "Porque `who` es el sujeto",
                ],
                correct_index: 2,
                explanation: "Al preguntar por quien hace la acción no hay auxiliar.",
            },
        ],
    },
    LessonSeed {
        path_slug: CONCEPTS,
        slug: "ingles-posesivos",
        title: "Posesivos: my, mine y 's",
        summary: "De quién es algo.",
        content_md: r#"# Posesivos: my, mine y 's

De quién es algo.

## Conceptos

- **my, your, his...**: van delante del nombre y no cambian en plural.
- **'s**: se añade a la persona que tiene algo, como en `Ana's car`.
- **mine, yours...**: sustituyen al nombre: `It's mine`.

La explicación completa, con ejemplos, está en el documento de la lección.
"#,
        concepts: &["my, your, his...", "'s", "mine, yours..."],
        order_index: 13,
        estimated_minutes: 5,
        questions: &[
            QuestionSeed {
                prompt: "¿Cómo se dice «la casa de mis padres»?",
                options: &[
                    "my parents' house",
                    "the house of my parents's",
                    "my parent's house",
                ],
                correct_index: 0,
                explanation: "Plural acabado en s: solo el apóstrofo. `my parent's` sería de uno solo.",
            },
            QuestionSeed {
                prompt: "«Ella llama a su madre».",
                options: &[
                    "She calls his mother",
                    "She calls its mother",
                    "She calls her mother",
                ],
                correct_index: 2,
                explanation: "El posesivo sigue al dueño, que es ella.",
            },
            QuestionSeed {
                prompt: "¿Cuál es correcta?",
                options: &["This bag is my", "This bag is mine", "This is mine bag"],
                correct_index: 1,
                explanation: "`Mine` va solo, sin nombre detrás.",
            },
        ],
    },
    LessonSeed {
        path_slug: CONCEPTS,
        slug: "ingles-adjetivos",
        title: "Adjetivos y descripciones",
        summary: "Describir personas y cosas: posición, orden e intensidad.",
        content_md: r#"# Adjetivos y descripciones

Describir personas y cosas: posición, orden e intensidad.

## Conceptos

- **posición**: el adjetivo va delante del nombre.
- **very / really**: refuerzan un adjetivo: `very good`.
- **-ed / -ing**: `bored` es cómo te sientes; `boring`, lo que lo causa.

La explicación completa, con ejemplos, está en el documento de la lección.
"#,
        concepts: &["posición", "very / really", "-ed / -ing"],
        order_index: 14,
        estimated_minutes: 5,
        questions: &[
            QuestionSeed {
                prompt: "¿Cómo dices que te aburres?",
                options: &["I'm boring", "I'm bored", "I bore"],
                correct_index: 1,
                explanation: "`Boring` describe lo que aburre.",
            },
            QuestionSeed {
                prompt: "¿Cuál es correcta?",
                options: &[
                    "a small white dog",
                    "a dog small white",
                    "a white small dog",
                ],
                correct_index: 0,
                explanation: "Delante del nombre, y el tamaño antes que el color.",
            },
            QuestionSeed {
                prompt: "¿Qué significa `It's too expensive`?",
                options: &[
                    "Es muy caro, y me gusta",
                    "También es caro",
                    "Es demasiado caro",
                ],
                correct_index: 2,
                explanation: "`Too` delante de un adjetivo indica exceso.",
            },
        ],
    },
    LessonSeed {
        path_slug: CONCEPTS,
        slug: "ingles-there-is",
        title: "There is y there are",
        summary: "Decir que hay algo, preguntar si lo hay y negarlo.",
        content_md: r#"# There is y there are

Decir que hay algo, preguntar si lo hay y negarlo.

## Conceptos

- **there is**: «hay», con singular.
- **there are**: «hay», con plural.
- **any**: se usa con plurales en preguntas y negaciones.

La explicación completa, con ejemplos, está en el documento de la lección.
"#,
        concepts: &["there is", "there are", "any"],
        order_index: 15,
        estimated_minutes: 5,
        questions: &[
            QuestionSeed {
                prompt: "«Hay tres sillas».",
                options: &[
                    "There are three chairs",
                    "There is three chairs",
                    "Have three chairs",
                ],
                correct_index: 0,
                explanation: "Con plural, `there are`.",
            },
            QuestionSeed {
                prompt: "¿Cómo preguntas si hay un baño?",
                options: &[
                    "There is a bathroom?",
                    "Has a bathroom?",
                    "Is there a bathroom?",
                ],
                correct_index: 2,
                explanation: "En la pregunta se invierte: `Is there`.",
            },
            QuestionSeed {
                prompt: "Completa: `There aren't ___ eggs.`",
                options: &["some", "any", "a"],
                correct_index: 1,
                explanation: "Con plurales en negativo se usa `any`.",
            },
        ],
    },
    LessonSeed {
        path_slug: CONCEPTS,
        slug: "ingles-lugar",
        title: "Preposiciones de lugar",
        summary: "In, on, at y cómo decir dónde está algo.",
        content_md: r#"# Preposiciones de lugar

In, on, at y cómo decir dónde está algo.

## Conceptos

- **in**: dentro de un espacio: `in the box`, `in Lima`.
- **on**: sobre una superficie, tocándola: `on the table`.
- **at**: en un punto o lugar concreto: `at the door`, `at work`.

La explicación completa, con ejemplos, está en el documento de la lección.
"#,
        concepts: &["in", "on", "at"],
        order_index: 16,
        estimated_minutes: 5,
        questions: &[
            QuestionSeed {
                prompt: "«El libro está en la mesa».",
                options: &[
                    "The book is in the table",
                    "The book is on the table",
                    "The book is at the table",
                ],
                correct_index: 1,
                explanation: "Está sobre una superficie.",
            },
            QuestionSeed {
                prompt: "¿Cuál es correcta?",
                options: &[
                    "I live near the park",
                    "I live near of the park",
                    "I live near to of the park",
                ],
                correct_index: 0,
                explanation: "`Near` va sin `of`.",
            },
            QuestionSeed {
                prompt: "¿Qué significa `in front of the bank`?",
                options: &["Detrás del banco", "Dentro del banco", "Delante del banco"],
                correct_index: 2,
                explanation: "Cruzando la calle sería `opposite`.",
            },
        ],
    },
    LessonSeed {
        path_slug: CONCEPTS,
        slug: "ingles-tiempo",
        title: "Preposiciones de tiempo",
        summary: "In, on y at para decir cuándo.",
        content_md: r#"# Preposiciones de tiempo

In, on y at para decir cuándo.

## Conceptos

- **at**: horas y momentos exactos: `at six`, `at night`.
- **on**: días y fechas: `on Monday`, `on May 3rd`.
- **in**: periodos largos: `in June`, `in 2020`, `in the morning`.

La explicación completa, con ejemplos, está en el documento de la lección.
"#,
        concepts: &["at", "on", "in"],
        order_index: 17,
        estimated_minutes: 5,
        questions: &[
            QuestionSeed {
                prompt: "Completa: `The class is ___ Tuesday.`",
                options: &["on", "in", "at"],
                correct_index: 0,
                explanation: "Los días llevan `on`.",
            },
            QuestionSeed {
                prompt: "¿Qué significa `Send it by Friday`?",
                options: &[
                    "Envíalo durante todo el viernes",
                    "Envíalo después del viernes",
                    "Envíalo el viernes como muy tarde",
                ],
                correct_index: 2,
                explanation: "`By` marca el límite.",
            },
            QuestionSeed {
                prompt: "¿Cuál es correcta?",
                options: &[
                    "See you in next week",
                    "See you next week",
                    "See you on next week",
                ],
                correct_index: 1,
                explanation: "Con `next` no hay preposición.",
            },
        ],
    },
    LessonSeed {
        path_slug: CONCEPTS,
        slug: "ingles-frecuencia",
        title: "Adverbios de frecuencia",
        summary: "Always, usually, sometimes, never y dónde se colocan.",
        content_md: r#"# Adverbios de frecuencia

Always, usually, sometimes, never y dónde se colocan.

## Conceptos

- **posición**: delante del verbo principal, pero detrás de `to be`.
- **never**: ya es negativo; no lleva `not`.
- **once / twice**: una vez, dos veces.

La explicación completa, con ejemplos, está en el documento de la lección.
"#,
        concepts: &["posición", "never", "once / twice"],
        order_index: 18,
        estimated_minutes: 5,
        questions: &[
            QuestionSeed {
                prompt: "¿Cuál es correcta?",
                options: &[
                    "She always is happy",
                    "She is always happy",
                    "Always she is happy",
                ],
                correct_index: 1,
                explanation: "Con `to be` el adverbio va detrás.",
            },
            QuestionSeed {
                prompt: "«Nunca bebo café».",
                options: &[
                    "I never drink coffee",
                    "I don't never drink coffee",
                    "I drink never coffee",
                ],
                correct_index: 0,
                explanation: "`Never` ya niega la frase.",
            },
            QuestionSeed {
                prompt: "¿Qué significa `twice a week`?",
                options: &["Cada dos semanas", "Dos semanas", "Dos veces por semana"],
                correct_index: 2,
                explanation: "Cada dos semanas sería `every two weeks`.",
            },
        ],
    },
    LessonSeed {
        path_slug: CONCEPTS,
        slug: "ingles-can",
        title: "Can y can't",
        summary: "Habilidad, permiso y peticiones.",
        content_md: r#"# Can y can't

Habilidad, permiso y peticiones.

## Conceptos

- **verbo modal**: no lleva -s ni auxiliar, y le sigue el verbo base.
- **can**: poder o saber hacer algo.
- **could**: forma más educada al pedir, y pasado de `can`.

La explicación completa, con ejemplos, está en el documento de la lección.
"#,
        concepts: &["verbo modal", "can", "could"],
        order_index: 19,
        estimated_minutes: 5,
        questions: &[
            QuestionSeed {
                prompt: "¿Cuál es correcta?",
                options: &[
                    "She can speak French",
                    "She cans speak French",
                    "She can to speak French",
                ],
                correct_index: 0,
                explanation: "Sin -s y sin `to`.",
            },
            QuestionSeed {
                prompt: "¿Cuál suena más educada?",
                options: &["Help me", "Can you help me?", "Could you help me?"],
                correct_index: 2,
                explanation: "`Could` suaviza la petición.",
            },
            QuestionSeed {
                prompt: "«Él sabe nadar».",
                options: &["He knows swim", "He can swim", "He can swims"],
                correct_index: 1,
                explanation: "Una habilidad se expresa con `can`.",
            },
        ],
    },
    LessonSeed {
        path_slug: CONCEPTS,
        slug: "ingles-imperativo",
        title: "Órdenes, consejos y propuestas",
        summary: "El imperativo, don't y let's.",
        content_md: r#"# Órdenes, consejos y propuestas

El imperativo, don't y let's.

## Conceptos

- **imperativo**: el verbo solo, sin sujeto: `Sit down`.
- **don't**: niega una orden: `Don't touch it`.
- **let's**: propone hacer algo juntos.

La explicación completa, con ejemplos, está en el documento de la lección.
"#,
        concepts: &["imperativo", "don't", "let's"],
        order_index: 20,
        estimated_minutes: 5,
        questions: &[
            QuestionSeed {
                prompt: "¿Cómo niegas `Open the door`?",
                options: &[
                    "Not open the door",
                    "Don't open the door",
                    "You no open the door",
                ],
                correct_index: 1,
                explanation: "La orden negativa empieza por `Don't`.",
            },
            QuestionSeed {
                prompt: "¿Qué expresa `Let's eat out`?",
                options: &["Una propuesta", "Una orden a otra persona", "Una pregunta"],
                correct_index: 0,
                explanation: "Incluye a quien habla.",
            },
            QuestionSeed {
                prompt: "¿Cuál es la mejor forma de pedir en un restaurante?",
                options: &[
                    "I want the soup",
                    "Give me the soup",
                    "I'd like the soup, please",
                ],
                correct_index: 2,
                explanation: "`I'd like` es la forma cortés.",
            },
        ],
    },
    LessonSeed {
        path_slug: CONCEPTS,
        slug: "ingles-cantidades",
        title: "Cantidades: some, any, much, many",
        summary: "Lo que se cuenta y lo que no se cuenta.",
        content_md: r#"# Cantidades: some, any, much, many

Lo que se cuenta y lo que no se cuenta.

## Conceptos

- **contable**: se puede contar: `one egg, two eggs`.
- **incontable**: no lleva plural ni `a`: `water`, `money`, `information`.
- **a lot of**: «mucho», con contables e incontables.

La explicación completa, con ejemplos, está en el documento de la lección.
"#,
        concepts: &["contable", "incontable", "a lot of"],
        order_index: 21,
        estimated_minutes: 5,
        questions: &[
            QuestionSeed {
                prompt: "Completa: `How ___ money do you have?`",
                options: &["much", "many", "few"],
                correct_index: 0,
                explanation: "`Money` es incontable.",
            },
            QuestionSeed {
                prompt: "¿Cuál es correcta?",
                options: &[
                    "I need an information",
                    "I need some informations",
                    "I need some information",
                ],
                correct_index: 2,
                explanation: "`Information` no se cuenta.",
            },
            QuestionSeed {
                prompt: "¿Qué indica `We have a little time`?",
                options: &[
                    "Que no hay tiempo",
                    "Que hay algo de tiempo",
                    "Que hay demasiado tiempo",
                ],
                correct_index: 1,
                explanation: "Sin la `a`, `little time` sería casi nada.",
            },
        ],
    },
    LessonSeed {
        path_slug: CONCEPTS,
        slug: "ingles-objeto",
        title: "Pronombres de objeto",
        summary: "Me, him, her, them: quién recibe la acción.",
        content_md: r#"# Pronombres de objeto

Me, him, her, them: quién recibe la acción.

## Conceptos

- **objeto**: quien recibe la acción; va detrás del verbo o de una preposición.
- **dos objetos**: `give me the book` o `give the book to me`.
- **each other**: el uno al otro.

La explicación completa, con ejemplos, está en el documento de la lección.
"#,
        concepts: &["objeto", "dos objetos", "each other"],
        order_index: 22,
        estimated_minutes: 5,
        questions: &[
            QuestionSeed {
                prompt: "«Ella me ayuda».",
                options: &["She me helps", "She helps me", "She helps I"],
                correct_index: 1,
                explanation: "El pronombre va detrás del verbo.",
            },
            QuestionSeed {
                prompt: "¿Cuál es correcta?",
                options: &[
                    "He told me the truth",
                    "He said me the truth",
                    "He told to me the truth",
                ],
                correct_index: 0,
                explanation: "`Tell` lleva la persona justo detrás.",
            },
            QuestionSeed {
                prompt: "«Me gustan los gatos».",
                options: &["Me like cats", "Cats like me", "I like cats"],
                correct_index: 2,
                explanation: "La persona es el sujeto de `like`.",
            },
        ],
    },
    LessonSeed {
        path_slug: CONCEPTS,
        slug: "ingles-presente-continuo",
        title: "Presente continuo",
        summary: "Lo que está pasando ahora: I am working.",
        content_md: r#"# Presente continuo

Lo que está pasando ahora: I am working.

## Conceptos

- **to be + -ing**: forma del continuo: `she is reading`.
- **ahora**: acción en curso o temporal.
- **planes cercanos**: también expresa citas ya acordadas.

La explicación completa, con ejemplos, está en el documento de la lección.
"#,
        concepts: &["to be + -ing", "ahora", "planes cercanos"],
        order_index: 23,
        estimated_minutes: 5,
        questions: &[
            QuestionSeed {
                prompt: "¿Cuál es correcta?",
                options: &["They are playing", "They playing", "They are play"],
                correct_index: 0,
                explanation: "Hacen falta `to be` y `-ing`.",
            },
            QuestionSeed {
                prompt: "¿Cómo se escribe `run` con -ing?",
                options: &["runing", "runeing", "running"],
                correct_index: 2,
                explanation: "Se dobla la consonante tras vocal corta acentuada.",
            },
            QuestionSeed {
                prompt: "¿Qué indica `I'm seeing Leo tomorrow`?",
                options: &[
                    "Algo que pasa ahora",
                    "Un plan ya acordado",
                    "Una costumbre",
                ],
                correct_index: 1,
                explanation: "El continuo sirve para citas ya fijadas.",
            },
        ],
    },
    LessonSeed {
        path_slug: CONCEPTS,
        slug: "ingles-simple-continuo",
        title: "¿Presente simple o continuo?",
        summary: "Elegir entre I work y I'm working.",
        content_md: r#"# ¿Presente simple o continuo?

Elegir entre I work y I'm working.

## Conceptos

- **permanente o temporal**: el simple es estable; el continuo, pasajero.
- **verbos de estado**: `know`, `want`, `like`... casi nunca van en continuo.
- **señal de tiempo**: `every day` pide simple; `now`, continuo.

La explicación completa, con ejemplos, está en el documento de la lección.
"#,
        concepts: &[
            "permanente o temporal",
            "verbos de estado",
            "señal de tiempo",
        ],
        order_index: 24,
        estimated_minutes: 5,
        questions: &[
            QuestionSeed {
                prompt: "¿Cuál es correcta?",
                options: &[
                    "I'm needing help now",
                    "I need help now",
                    "I needing help now",
                ],
                correct_index: 1,
                explanation: "`Need` es un verbo de estado.",
            },
            QuestionSeed {
                prompt: "¿Qué pregunta por la profesión?",
                options: &[
                    "What do you do?",
                    "What are you doing?",
                    "What do you doing?",
                ],
                correct_index: 0,
                explanation: "El simple habla de lo habitual.",
            },
            QuestionSeed {
                prompt: "«Estoy de acuerdo».",
                options: &["I'm agree", "I'm agreeing", "I agree"],
                correct_index: 2,
                explanation: "`Agree` es un verbo, no un adjetivo.",
            },
        ],
    },
    LessonSeed {
        path_slug: CONCEPTS,
        slug: "ingles-pasado-be",
        title: "Was y were",
        summary: "El pasado de to be: era, estaba, fui, estuve.",
        content_md: r#"# Was y were

El pasado de to be: era, estaba, fui, estuve.

## Conceptos

- **was**: pasado con `I`, `he`, `she`, `it`.
- **were**: pasado con `you`, `we`, `they`.
- **ago**: hace, contando desde ahora: `two years ago`.

La explicación completa, con ejemplos, está en el documento de la lección.
"#,
        concepts: &["was", "were", "ago"],
        order_index: 25,
        estimated_minutes: 5,
        questions: &[
            QuestionSeed {
                prompt: "Completa: `We ___ very happy yesterday.`",
                options: &["were", "was", "are"],
                correct_index: 0,
                explanation: "`We` lleva `were`.",
            },
            QuestionSeed {
                prompt: "«Nací en mayo».",
                options: &["I born in May", "I am born in May", "I was born in May"],
                correct_index: 2,
                explanation: "`To be born` va en pasado con `was`.",
            },
            QuestionSeed {
                prompt: "¿Cuál es correcta?",
                options: &[
                    "I was there ago an hour",
                    "I was there an hour ago",
                    "I was there before an hour",
                ],
                correct_index: 1,
                explanation: "`Ago` va detrás de la cantidad de tiempo.",
            },
        ],
    },
    LessonSeed {
        path_slug: CONCEPTS,
        slug: "ingles-pasado-simple",
        title: "Pasado simple: verbos regulares",
        summary: "Acciones terminadas: -ed, did y didn't.",
        content_md: r#"# Pasado simple: verbos regulares

Acciones terminadas: -ed, did y didn't.

## Conceptos

- **-ed**: terminación del pasado regular, igual para todas las personas.
- **did**: auxiliar del pasado para preguntar y negar.
- **acción terminada**: ocurrió en un momento que ya acabó.

La explicación completa, con ejemplos, está en el documento de la lección.
"#,
        concepts: &["-ed", "did", "acción terminada"],
        order_index: 26,
        estimated_minutes: 5,
        questions: &[
            QuestionSeed {
                prompt: "¿Cuál es correcta?",
                options: &[
                    "Did they arrived on time?",
                    "Did they arrive on time?",
                    "They did arrived on time?",
                ],
                correct_index: 1,
                explanation: "Tras `did`, el verbo base.",
            },
            QuestionSeed {
                prompt: "¿Cuál es el pasado de `study`?",
                options: &["studied", "studyed", "studed"],
                correct_index: 0,
                explanation: "Consonante + y pasa a `ied`.",
            },
            QuestionSeed {
                prompt: "¿En cuál suena una sílaba más por la -ed?",
                options: &["worked", "played", "wanted"],
                correct_index: 2,
                explanation: "Solo tras t o d.",
            },
        ],
    },
    LessonSeed {
        path_slug: CONCEPTS,
        slug: "ingles-irregulares",
        title: "Pasado simple: verbos irregulares",
        summary: "Los pasados que hay que aprender: went, had, saw.",
        content_md: r#"# Pasado simple: verbos irregulares

Los pasados que hay que aprender: went, had, saw.

## Conceptos

- **irregular**: su pasado no termina en -ed.
- **went**: pasado de `go`.
- **familias**: grupos con el mismo cambio, como `sing`, `sang`.

La explicación completa, con ejemplos, está en el documento de la lección.
"#,
        concepts: &["irregular", "went", "familias"],
        order_index: 27,
        estimated_minutes: 5,
        questions: &[
            QuestionSeed {
                prompt: "¿Cuál es el pasado de `buy`?",
                options: &["bought", "buyed", "brought"],
                correct_index: 0,
                explanation: "`Brought` es el pasado de `bring`.",
            },
            QuestionSeed {
                prompt: "¿Cuál es correcta?",
                options: &["I didn't saw him", "I not saw him", "I didn't see him"],
                correct_index: 2,
                explanation: "Tras `didn't`, el verbo base.",
            },
            QuestionSeed {
                prompt: "¿Cómo suena `read` en pasado?",
                options: &["Como en presente", "Como `red`", "«rided»"],
                correct_index: 1,
                explanation: "Se escribe igual, pero la vocal cambia.",
            },
        ],
    },
    LessonSeed {
        path_slug: CONCEPTS,
        slug: "ingles-pasado-continuo",
        title: "Pasado continuo",
        summary: "Lo que estaba pasando cuando ocurrió otra cosa.",
        content_md: r#"# Pasado continuo

Lo que estaba pasando cuando ocurrió otra cosa.

## Conceptos

- **was / were + -ing**: «estaba haciendo».
- **while**: mientras; suele ir con el continuo.
- **when**: cuando; introduce la acción que interrumpe.

La explicación completa, con ejemplos, está en el documento de la lección.
"#,
        concepts: &["was / were + -ing", "while", "when"],
        order_index: 28,
        estimated_minutes: 5,
        questions: &[
            QuestionSeed {
                prompt: "Completa: `I ___ when the phone rang.`",
                options: &["slept was", "was sleeping", "were sleeping"],
                correct_index: 1,
                explanation: "Acción en curso interrumpida.",
            },
            QuestionSeed {
                prompt: "En `When she arrived, we ate`, ¿qué pasó antes?",
                options: &["Ella llegó", "Comimos", "Fue a la vez"],
                correct_index: 0,
                explanation: "Con dos simples las acciones van una tras otra.",
            },
            QuestionSeed {
                prompt: "¿Qué palabra acompaña a la acción larga?",
                options: &["ago", "yet", "while"],
                correct_index: 2,
                explanation: "`While I was cooking...`",
            },
        ],
    },
    LessonSeed {
        path_slug: CONCEPTS,
        slug: "ingles-futuro",
        title: "El futuro: will y going to",
        summary: "Decidir, planear y predecir.",
        content_md: r#"# El futuro: will y going to

Decidir, planear y predecir.

## Conceptos

- **will**: decisiones del momento, promesas y predicciones.
- **going to**: planes ya pensados o lo que está a punto de pasar.
- **won't**: forma corta de `will not`.

La explicación completa, con ejemplos, está en el documento de la lección.
"#,
        concepts: &["will", "going to", "won't"],
        order_index: 29,
        estimated_minutes: 5,
        questions: &[
            QuestionSeed {
                prompt: "Suena el teléfono y decides cogerlo.",
                options: &["I'll answer it", "I'm going to answer it", "I answer it"],
                correct_index: 0,
                explanation: "Decisión tomada en ese momento.",
            },
            QuestionSeed {
                prompt: "¿Cuál es correcta?",
                options: &[
                    "I'll call you when I will get home",
                    "I call you when I will get home",
                    "I'll call you when I get home",
                ],
                correct_index: 2,
                explanation: "Tras `when` se usa el presente.",
            },
            QuestionSeed {
                prompt: "¿Qué significa `She won't come`?",
                options: &["Que quiere venir", "Que no vendrá", "Que no vino"],
                correct_index: 1,
                explanation: "`Won't` es `will not`.",
            },
        ],
    },
    LessonSeed {
        path_slug: CONCEPTS,
        slug: "ingles-comparativos",
        title: "Comparativos",
        summary: "Más que, menos que y tan como.",
        content_md: r#"# Comparativos

Más que, menos que y tan como.

## Conceptos

- **-er than**: adjetivos cortos: `taller than`.
- **more ... than**: adjetivos largos: `more expensive than`.
- **as ... as**: tan... como.

La explicación completa, con ejemplos, está en el documento de la lección.
"#,
        concepts: &["-er than", "more ... than", "as ... as"],
        order_index: 30,
        estimated_minutes: 5,
        questions: &[
            QuestionSeed {
                prompt: "¿Cuál es correcta?",
                options: &[
                    "This is more easy than that",
                    "This is easier than that",
                    "This is easier that that",
                ],
                correct_index: 1,
                explanation: "`Easy` es corto y termina en y: `easier`.",
            },
            QuestionSeed {
                prompt: "¿Cómo se refuerza `better`?",
                options: &["much better", "very better", "more better"],
                correct_index: 0,
                explanation: "Con comparativos se usa `much`.",
            },
            QuestionSeed {
                prompt: "«No es tan caro como pensaba».",
                options: &[
                    "It's not so expensive than I thought",
                    "It's not more expensive as I thought",
                    "It's not as expensive as I thought",
                ],
                correct_index: 2,
                explanation: "La estructura es `as ... as`.",
            },
        ],
    },
    LessonSeed {
        path_slug: CONCEPTS,
        slug: "ingles-superlativos",
        title: "Superlativos",
        summary: "El más, el mejor y el peor.",
        content_md: r#"# Superlativos

El más, el mejor y el peor.

## Conceptos

- **the -est**: adjetivos cortos: `the tallest`.
- **the most**: adjetivos largos: `the most beautiful`.
- **in / of**: `in` con lugares y grupos; `of` con periodos y cantidades.

La explicación completa, con ejemplos, está en el documento de la lección.
"#,
        concepts: &["the -est", "the most", "in / of"],
        order_index: 31,
        estimated_minutes: 5,
        questions: &[
            QuestionSeed {
                prompt: "«El edificio más alto de la ciudad».",
                options: &[
                    "the tallest building in the city",
                    "the most tall building of the city",
                    "the taller building in the city",
                ],
                correct_index: 0,
                explanation: "Adjetivo corto, y `in` con lugares.",
            },
            QuestionSeed {
                prompt: "¿Cuál es el superlativo de `bad`?",
                options: &["the baddest", "the worse", "the worst"],
                correct_index: 2,
                explanation: "`Worse` es el comparativo.",
            },
            QuestionSeed {
                prompt: "¿Cuál es correcta?",
                options: &[
                    "one of the best book",
                    "one of the best books",
                    "one of best books",
                ],
                correct_index: 1,
                explanation: "Tras `one of the` va un plural.",
            },
        ],
    },
    LessonSeed {
        path_slug: CONCEPTS,
        slug: "ingles-obligacion",
        title: "Must, have to y should",
        summary: "Obligaciones, prohibiciones y consejos.",
        content_md: r#"# Must, have to y should

Obligaciones, prohibiciones y consejos.

## Conceptos

- **have to**: obligación que viene de fuera; se niega con `don't have to`.
- **mustn't**: está prohibido.
- **should**: consejo: «deberías».

La explicación completa, con ejemplos, está en el documento de la lección.
"#,
        concepts: &["have to", "mustn't", "should"],
        order_index: 32,
        estimated_minutes: 5,
        questions: &[
            QuestionSeed {
                prompt: "«No hace falta que vengas».",
                options: &[
                    "You mustn't come",
                    "You don't have to come",
                    "You shouldn't to come",
                ],
                correct_index: 1,
                explanation: "`Mustn't` prohibiría venir.",
            },
            QuestionSeed {
                prompt: "Pasado de `I must leave`.",
                options: &["I had to leave", "I musted leave", "I must left"],
                correct_index: 0,
                explanation: "`Must` toma prestado `had to`.",
            },
            QuestionSeed {
                prompt: "¿Cuál es un consejo?",
                options: &[
                    "You have to sleep more",
                    "You mustn't sleep more",
                    "You should sleep more",
                ],
                correct_index: 2,
                explanation: "`Should` equivale a «deberías».",
            },
        ],
    },
    LessonSeed {
        path_slug: CONCEPTS,
        slug: "ingles-gerundio-infinitivo",
        title: "¿To do o doing?",
        summary: "Qué forma lleva el segundo verbo.",
        content_md: r#"# ¿To do o doing?

Qué forma lleva el segundo verbo.

## Conceptos

- **-ing**: tras `enjoy`, `finish`, `avoid`... y tras preposición.
- **to + verbo**: tras `want`, `need`, `decide`, `hope`....
- **verbo como sujeto**: también lleva -ing: `Swimming is fun`.

La explicación completa, con ejemplos, está en el documento de la lección.
"#,
        concepts: &["-ing", "to + verbo", "verbo como sujeto"],
        order_index: 33,
        estimated_minutes: 5,
        questions: &[
            QuestionSeed {
                prompt: "¿Cuál es correcta?",
                options: &[
                    "I enjoy playing chess",
                    "I enjoy to play chess",
                    "I enjoy play chess",
                ],
                correct_index: 0,
                explanation: "`Enjoy` pide -ing.",
            },
            QuestionSeed {
                prompt: "«Quiero que me llames».",
                options: &[
                    "I want that you call me",
                    "I want you call me",
                    "I want you to call me",
                ],
                correct_index: 2,
                explanation: "Persona + `to` + verbo.",
            },
            QuestionSeed {
                prompt: "Completa: `She left without ___ goodbye.`",
                options: &["to say", "saying", "say"],
                correct_index: 1,
                explanation: "Tras una preposición va -ing.",
            },
        ],
    },
    LessonSeed {
        path_slug: CONCEPTS,
        slug: "ingles-presente-perfecto",
        title: "Presente perfecto",
        summary: "Experiencias y resultados: I have done.",
        content_md: r#"# Presente perfecto

Experiencias y resultados: I have done.

## Conceptos

- **have + participio**: `I have seen`, `she has eaten`.
- **ever / never**: alguna vez, nunca, al hablar de experiencias.
- **already / yet / just**: ya, todavía o ya en preguntas, y acabar de.

La explicación completa, con ejemplos, está en el documento de la lección.
"#,
        concepts: &["have + participio", "ever / never", "already / yet / just"],
        order_index: 34,
        estimated_minutes: 5,
        questions: &[
            QuestionSeed {
                prompt: "¿Cuál es correcta?",
                options: &["I have ate", "I have eaten", "I have eat"],
                correct_index: 1,
                explanation: "El participio de `eat` es `eaten`.",
            },
            QuestionSeed {
                prompt: "«Acabo de llegar».",
                options: &[
                    "I've just arrived",
                    "I just have arrive",
                    "I finish to arrive",
                ],
                correct_index: 0,
                explanation: "`Just` va entre `have` y el participio.",
            },
            QuestionSeed {
                prompt: "¿Dónde está si `She has gone to Rome`?",
                options: &["Ya ha vuelto", "No se sabe si fue", "En Roma"],
                correct_index: 2,
                explanation: "Si hubiera vuelto sería `has been`.",
            },
        ],
    },
    LessonSeed {
        path_slug: CONCEPTS,
        slug: "ingles-perfecto-o-pasado",
        title: "¿Perfecto o pasado?",
        summary: "Elegir entre I have done y I did.",
        content_md: r#"# ¿Perfecto o pasado?

Elegir entre I have done y I did.

## Conceptos

- **momento terminado**: `yesterday`, `last week`, `in 2010` piden pasado simple.
- **tiempo abierto**: `today`, `this week`, `ever` permiten el perfecto.
- **detalles**: tras la noticia en perfecto, los detalles van en pasado.

La explicación completa, con ejemplos, está en el documento de la lección.
"#,
        concepts: &["momento terminado", "tiempo abierto", "detalles"],
        order_index: 35,
        estimated_minutes: 5,
        questions: &[
            QuestionSeed {
                prompt: "Completa: `I ___ him last night.`",
                options: &["saw", "have seen", "have saw"],
                correct_index: 0,
                explanation: "`Last night` ya terminó.",
            },
            QuestionSeed {
                prompt: "¿Cuál es correcta?",
                options: &[
                    "When have you bought it?",
                    "When you have bought it?",
                    "When did you buy it?",
                ],
                correct_index: 2,
                explanation: "`When` pregunta por un momento concreto.",
            },
            QuestionSeed {
                prompt: "¿Por qué `I've had two meetings today`?",
                options: &[
                    "Porque fueron dos",
                    "Porque hoy no ha terminado",
                    "Porque es una rutina",
                ],
                correct_index: 1,
                explanation: "El periodo sigue abierto.",
            },
        ],
    },
    LessonSeed {
        path_slug: CONCEPTS,
        slug: "ingles-for-since",
        title: "For, since y how long",
        summary: "Lo que empezó en el pasado y sigue.",
        content_md: r#"# For, since y how long

Lo que empezó en el pasado y sigue.

## Conceptos

- **for**: durante una cantidad de tiempo: `for two years`.
- **since**: desde un momento: `since 2020`.
- **perfecto continuo**: `have been` + -ing: insiste en la duración.

La explicación completa, con ejemplos, está en el documento de la lección.
"#,
        concepts: &["for", "since", "perfecto continuo"],
        order_index: 36,
        estimated_minutes: 5,
        questions: &[
            QuestionSeed {
                prompt: "Completa: `I've known him ___ 2015.`",
                options: &["for", "since", "from"],
                correct_index: 1,
                explanation: "Es el momento de inicio.",
            },
            QuestionSeed {
                prompt: "«Llevo una hora esperando».",
                options: &[
                    "I've been waiting for an hour",
                    "I'm waiting since an hour",
                    "I wait for an hour",
                ],
                correct_index: 0,
                explanation: "Empezó antes y continúa.",
            },
            QuestionSeed {
                prompt: "¿Qué indica `I lived in Rome for a year`?",
                options: &[
                    "Que sigo viviendo allí",
                    "Que voy a vivir allí",
                    "Que ya no vivo allí",
                ],
                correct_index: 2,
                explanation: "El pasado simple cierra la acción.",
            },
        ],
    },
    LessonSeed {
        path_slug: CONCEPTS,
        slug: "ingles-condicional-1",
        title: "Condicionales reales",
        summary: "Si pasa esto, pasará aquello.",
        content_md: r#"# Condicionales reales

Si pasa esto, pasará aquello.

## Conceptos

- **condicional cero**: verdades: `If you heat ice, it melts`.
- **primer condicional**: futuro posible: `If it rains, I will stay`.
- **unless**: a menos que.

La explicación completa, con ejemplos, está en el documento de la lección.
"#,
        concepts: &["condicional cero", "primer condicional", "unless"],
        order_index: 37,
        estimated_minutes: 5,
        questions: &[
            QuestionSeed {
                prompt: "¿Cuál es correcta?",
                options: &[
                    "If I see him, I'll tell him",
                    "If I will see him, I'll tell him",
                    "If I see him, I tell him tomorrow",
                ],
                correct_index: 0,
                explanation: "Tras `if`, presente; en el resultado, `will`.",
            },
            QuestionSeed {
                prompt: "¿Qué significa `unless you study`?",
                options: &["Si estudias", "Aunque estudies", "Si no estudias"],
                correct_index: 2,
                explanation: "`Unless` equivale a `if not`.",
            },
            QuestionSeed {
                prompt: "¿Qué sugiere `when she arrives`?",
                options: &[
                    "Que quizá no llegue",
                    "Que es seguro que llegará",
                    "Que ya llegó",
                ],
                correct_index: 1,
                explanation: "Para la duda se usa `if`.",
            },
        ],
    },
    LessonSeed {
        path_slug: CONCEPTS,
        slug: "ingles-condicional-2",
        title: "Condicionales imaginarios",
        summary: "Si tuviera, haría: el segundo condicional.",
        content_md: r#"# Condicionales imaginarios

Si tuviera, haría: el segundo condicional.

## Conceptos

- **if + pasado**: imagina algo que no es verdad ahora.
- **would**: «-ría»: lo que pasaría.
- **if I were you**: «yo que tú», para dar consejos.

La explicación completa, con ejemplos, está en el documento de la lección.
"#,
        concepts: &["if + pasado", "would", "if I were you"],
        order_index: 38,
        estimated_minutes: 5,
        questions: &[
            QuestionSeed {
                prompt: "¿Cuál es correcta?",
                options: &[
                    "If I would have time, I would go",
                    "If I had time, I would go",
                    "If I have time, I would go",
                ],
                correct_index: 1,
                explanation: "Pasado tras `if`, y `would` en el resultado.",
            },
            QuestionSeed {
                prompt: "«Yo que tú, esperaría».",
                options: &[
                    "If I were you, I'd wait",
                    "If I am you, I'd wait",
                    "If I was you, I'll wait",
                ],
                correct_index: 0,
                explanation: "Es la expresión fija para aconsejar.",
            },
            QuestionSeed {
                prompt: "¿Qué significa `I wish I knew`?",
                options: &["Quería saberlo", "Lo sabré", "Ojalá lo supiera"],
                correct_index: 2,
                explanation: "`Wish` + pasado: deseo sobre el presente.",
            },
        ],
    },
    LessonSeed {
        path_slug: CONCEPTS,
        slug: "ingles-phrasal-verbs",
        title: "Phrasal verbs",
        summary: "Verbos que cambian de significado con una partícula.",
        content_md: r#"# Phrasal verbs

Verbos que cambian de significado con una partícula.

## Conceptos

- **phrasal verb**: verbo + partícula, con significado propio: `give up`, rendirse.
- **separable**: el objeto puede ir en medio: `turn the light off`.
- **pronombre en medio**: `turn it off`, nunca «turn off it».

La explicación completa, con ejemplos, está en el documento de la lección.
"#,
        concepts: &["phrasal verb", "separable", "pronombre en medio"],
        order_index: 39,
        estimated_minutes: 5,
        questions: &[
            QuestionSeed {
                prompt: "¿Qué significa `give up`?",
                options: &["Rendirse", "Devolver", "Regalar"],
                correct_index: 0,
                explanation: "Devolver es `give back`.",
            },
            QuestionSeed {
                prompt: "¿Cuál es correcta?",
                options: &["Put on it", "On put it", "Put it on"],
                correct_index: 2,
                explanation: "El pronombre va en medio.",
            },
            QuestionSeed {
                prompt: "«Estoy buscando mis gafas».",
                options: &[
                    "I'm looking after my glasses",
                    "I'm looking for my glasses",
                    "I'm looking my glasses",
                ],
                correct_index: 1,
                explanation: "`Look after` es cuidar.",
            },
        ],
    },
    LessonSeed {
        path_slug: CONCEPTS,
        slug: "ingles-conectores",
        title: "Conectores",
        summary: "Unir ideas: because, so, although, however.",
        content_md: r#"# Conectores

Unir ideas: because, so, although, however.

## Conceptos

- **however**: sin embargo; empieza frase y lleva coma.
- **although**: aunque; une dos frases.
- **so**: así que; indica la consecuencia.

La explicación completa, con ejemplos, está en el documento de la lección.
"#,
        concepts: &["however", "although", "so"],
        order_index: 40,
        estimated_minutes: 5,
        questions: &[
            QuestionSeed {
                prompt: "Completa: `___ the rain, we went out.`",
                options: &["Although", "Despite", "However"],
                correct_index: 1,
                explanation: "Le sigue un nombre, no una frase.",
            },
            QuestionSeed {
                prompt: "¿Cuál es correcta?",
                options: &[
                    "I was tired, so I went home",
                    "I was tired, because I went home",
                    "Although I was tired, but I went home",
                ],
                correct_index: 0,
                explanation: "`So` introduce la consecuencia.",
            },
            QuestionSeed {
                prompt: "`I don't like fish.` ¿Cómo dices «Yo tampoco»?",
                options: &["Me too", "I also", "Me neither"],
                correct_index: 2,
                explanation: "`Me too` acompaña a frases afirmativas.",
            },
        ],
    },
    LessonSeed {
        path_slug: CONCEPTS,
        slug: "ingles-relativos",
        title: "Oraciones con who, which y that",
        summary: "Dar más información sobre alguien o algo.",
        content_md: r#"# Oraciones con who, which y that

Dar más información sobre alguien o algo.

## Conceptos

- **who**: para personas.
- **which**: para cosas.
- **that**: para personas o cosas, si la información es necesaria.

La explicación completa, con ejemplos, está en el documento de la lección.
"#,
        concepts: &["who", "which", "that"],
        order_index: 41,
        estimated_minutes: 5,
        questions: &[
            QuestionSeed {
                prompt: "Completa: `The woman ___ lives here is a doctor.`",
                options: &["who", "which", "where"],
                correct_index: 0,
                explanation: "Es una persona y es el sujeto.",
            },
            QuestionSeed {
                prompt: "¿En cuál se puede quitar `that`?",
                options: &[
                    "The dog that bit me",
                    "The key that opens the door",
                    "The film that I saw",
                ],
                correct_index: 2,
                explanation: "El sujeto es `I`, así que `that` sobra.",
            },
            QuestionSeed {
                prompt: "«Lo que necesito es dormir».",
                options: &[
                    "That I need is sleep",
                    "What I need is sleep",
                    "Which I need is sleep",
                ],
                correct_index: 1,
                explanation: "«Lo que» es `what`.",
            },
        ],
    },
    LessonSeed {
        path_slug: CONCEPTS,
        slug: "ingles-used-to",
        title: "Used to y be used to",
        summary: "Lo que solías hacer y a lo que estás acostumbrado.",
        content_md: r#"# Used to y be used to

Lo que solías hacer y a lo que estás acostumbrado.

## Conceptos

- **used to**: costumbre o situación pasada que ya no existe.
- **be used to**: estar acostumbrado a; le sigue un nombre o -ing.
- **get used to**: acostumbrarse a.

La explicación completa, con ejemplos, está en el documento de la lección.
"#,
        concepts: &["used to", "be used to", "get used to"],
        order_index: 42,
        estimated_minutes: 5,
        questions: &[
            QuestionSeed {
                prompt: "«Antes fumaba».",
                options: &["I'm used to smoking", "I used to smoke", "I use to smoke"],
                correct_index: 1,
                explanation: "Costumbre pasada que ya terminó.",
            },
            QuestionSeed {
                prompt: "Completa: `She is used to ___ alone.`",
                options: &["living", "live", "lived"],
                correct_index: 0,
                explanation: "Tras `be used to`, -ing.",
            },
            QuestionSeed {
                prompt: "«Suelo cenar tarde».",
                options: &[
                    "I use to have dinner late",
                    "I used to have dinner late",
                    "I usually have dinner late",
                ],
                correct_index: 2,
                explanation: "En presente se usa `usually`.",
            },
        ],
    },
    LessonSeed {
        path_slug: CONCEPTS,
        slug: "ingles-posibilidad",
        title: "May, might, could y must",
        summary: "Decir cuán seguro estás de algo.",
        content_md: r#"# May, might, could y must

Decir cuán seguro estás de algo.

## Conceptos

- **might / may**: quizá; no es seguro.
- **must be**: seguro que sí: una deducción.
- **can't be**: seguro que no.

La explicación completa, con ejemplos, está en el documento de la lección.
"#,
        concepts: &["might / may", "must be", "can't be"],
        order_index: 43,
        estimated_minutes: 5,
        questions: &[
            QuestionSeed {
                prompt: "Las luces están encendidas. ¿Qué deduces?",
                options: &[
                    "They must be at home",
                    "They can't be at home",
                    "They should to be at home",
                ],
                correct_index: 0,
                explanation: "Una deducción casi segura.",
            },
            QuestionSeed {
                prompt: "«Quizá llueva».",
                options: &["It must rain", "It can't rain", "It might rain"],
                correct_index: 2,
                explanation: "`Might` expresa posibilidad.",
            },
            QuestionSeed {
                prompt: "«Deberías haber llamado».",
                options: &[
                    "You should called",
                    "You should have called",
                    "You must call",
                ],
                correct_index: 1,
                explanation: "Modal + `have` + participio.",
            },
        ],
    },
    LessonSeed {
        path_slug: CONCEPTS,
        slug: "ingles-pasado-perfecto",
        title: "Pasado perfecto",
        summary: "Lo que ya había ocurrido antes.",
        content_md: r#"# Pasado perfecto

Lo que ya había ocurrido antes.

## Conceptos

- **had + participio**: «había hecho», igual para todas las personas.
- **anterior a otro pasado**: ordena dos hechos: primero el del `had`.
- **by the time**: para cuando, en el momento en que.

La explicación completa, con ejemplos, está en el documento de la lección.
"#,
        concepts: &["had + participio", "anterior a otro pasado", "by the time"],
        order_index: 44,
        estimated_minutes: 5,
        questions: &[
            QuestionSeed {
                prompt: "En `When I called, she had left`, ¿qué pasó antes?",
                options: &["Yo llamé", "Ella se fue", "A la vez"],
                correct_index: 1,
                explanation: "`Had` marca el hecho anterior.",
            },
            QuestionSeed {
                prompt: "¿Qué es `'d` en `He'd gone`?",
                options: &["had", "would", "did"],
                correct_index: 0,
                explanation: "Le sigue un participio.",
            },
            QuestionSeed {
                prompt: "Completa: `I had never ___ sushi before.`",
                options: &["ate", "eat", "eaten"],
                correct_index: 2,
                explanation: "Participio de `eat`.",
            },
        ],
    },
    LessonSeed {
        path_slug: CONCEPTS,
        slug: "ingles-condicional-3",
        title: "Lo que habría pasado",
        summary: "El tercer condicional y los arrepentimientos.",
        content_md: r#"# Lo que habría pasado

El tercer condicional y los arrepentimientos.

## Conceptos

- **if + had + participio**: condición que ya no se puede cambiar.
- **would have + participio**: el resultado que no ocurrió.
- **wish + had**: lamentar algo del pasado.

La explicación completa, con ejemplos, está en el documento de la lección.
"#,
        concepts: &[
            "if + had + participio",
            "would have + participio",
            "wish + had",
        ],
        order_index: 45,
        estimated_minutes: 5,
        questions: &[
            QuestionSeed {
                prompt: "¿Qué pasó en `If I had run, I would have caught the bus`?",
                options: &[
                    "No corrí y perdí el autobús",
                    "Corrí y lo cogí",
                    "Corrí, pero lo perdí",
                ],
                correct_index: 0,
                explanation: "El tercer condicional imagina lo contrario de lo que ocurrió.",
            },
            QuestionSeed {
                prompt: "¿Cuál es correcta?",
                options: &[
                    "If she would have asked, I had helped",
                    "If she asked, I would have help",
                    "If she had asked, I would have helped",
                ],
                correct_index: 2,
                explanation: "`Had` tras `if`; `would have` en el resultado.",
            },
            QuestionSeed {
                prompt: "«Ojalá hubiera ido».",
                options: &[
                    "I wish I went yesterday",
                    "I wish I had gone",
                    "I wish I would go",
                ],
                correct_index: 1,
                explanation: "Un deseo sobre el pasado lleva `had`.",
            },
        ],
    },
    LessonSeed {
        path_slug: CONCEPTS,
        slug: "ingles-pasiva",
        title: "La voz pasiva",
        summary: "Cuando importa más lo que pasó que quién lo hizo.",
        content_md: r#"# La voz pasiva

Cuando importa más lo que pasó que quién lo hizo.

## Conceptos

- **to be + participio**: forma de la pasiva: `it was built`.
- **by**: introduce a quien hace la acción, si interesa.
- **«se» impersonal**: suele traducirse con la pasiva: `English is spoken`.

La explicación completa, con ejemplos, está en el documento de la lección.
"#,
        concepts: &["to be + participio", "by", "«se» impersonal"],
        order_index: 46,
        estimated_minutes: 5,
        questions: &[
            QuestionSeed {
                prompt: "¿Cuál es correcta?",
                options: &[
                    "The house was build in 1900",
                    "The house was built in 1900",
                    "The house built in 1900 was",
                ],
                correct_index: 1,
                explanation: "`Built` es el participio de `build`.",
            },
            QuestionSeed {
                prompt: "«Aquí se habla inglés».",
                options: &[
                    "English is spoken here",
                    "English speaks here",
                    "It speaks English here",
                ],
                correct_index: 0,
                explanation: "El «se» impersonal pasa a pasiva.",
            },
            QuestionSeed {
                prompt: "¿Qué significa `I had my car repaired`?",
                options: &[
                    "Yo reparé el coche",
                    "Tenía que repararlo",
                    "Me repararon el coche",
                ],
                correct_index: 2,
                explanation: "`Have` + objeto + participio: lo hace otra persona.",
            },
        ],
    },
    LessonSeed {
        path_slug: CONCEPTS,
        slug: "ingles-estilo-indirecto",
        title: "Contar lo que alguien dijo",
        summary: "Estilo indirecto: he said that...",
        content_md: r#"# Contar lo que alguien dijo

Estilo indirecto: he said that...

## Conceptos

- **un paso atrás**: el tiempo del verbo retrocede: `am` pasa a `was`.
- **if**: introduce una pregunta de sí o no: `she asked if...`.
- **told**: necesita a la persona: `he told me`.

La explicación completa, con ejemplos, está en el documento de la lección.
"#,
        concepts: &["un paso atrás", "if", "told"],
        order_index: 47,
        estimated_minutes: 5,
        questions: &[
            QuestionSeed {
                prompt: "`\"I am busy\"`, dijo él.",
                options: &[
                    "He said he was busy",
                    "He said me he is busy",
                    "He told he was busy",
                ],
                correct_index: 0,
                explanation: "`Am` retrocede a `was`, y `tell` exigiría persona.",
            },
            QuestionSeed {
                prompt: "¿Cuál es correcta?",
                options: &[
                    "She asked where did I work",
                    "She asked where do I worked",
                    "She asked where I worked",
                ],
                correct_index: 2,
                explanation: "La pregunta indirecta va en orden normal.",
            },
            QuestionSeed {
                prompt: "`\"Don't touch it\"`, me dijo.",
                options: &[
                    "He told me to not touched it",
                    "He told me not to touch it",
                    "He said me don't touch it",
                ],
                correct_index: 1,
                explanation: "Orden negativa: `not to` + verbo.",
            },
        ],
    },
    LessonSeed {
        path_slug: CONCEPTS,
        slug: "ingles-falsos-amigos",
        title: "Falsos amigos",
        summary: "Palabras que se parecen al español y significan otra cosa.",
        content_md: r#"# Falsos amigos

Palabras que se parecen al español y significan otra cosa.

## Conceptos

- **falso amigo**: palabra parecida con distinto significado.
- **actually**: «en realidad», no «actualmente».
- **make / do**: los dos son «hacer», pero no se intercambian.

La explicación completa, con ejemplos, está en el documento de la lección.
"#,
        concepts: &["falso amigo", "actually", "make / do"],
        order_index: 48,
        estimated_minutes: 5,
        questions: &[
            QuestionSeed {
                prompt: "¿Qué significa `actually`?",
                options: &["Actualmente", "En realidad", "Actuar"],
                correct_index: 1,
                explanation: "«Actualmente» es `currently`.",
            },
            QuestionSeed {
                prompt: "¿Dónde compras libros?",
                options: &["In a bookshop", "In a library", "In a folder"],
                correct_index: 0,
                explanation: "En una `library` se toman prestados.",
            },
            QuestionSeed {
                prompt: "Completa: `I ___ a mistake.`",
                options: &["did", "took", "made"],
                correct_index: 2,
                explanation: "Los errores se «hacen» con `make`.",
            },
        ],
    },
    LessonSeed {
        path_slug: CONCEPTS,
        slug: "ingles-vocabulario-tecnico",
        title: "Vocabulario técnico",
        summary: "Las palabras que aparecen en el código y en las herramientas.",
        content_md: r#"# Vocabulario técnico

Las palabras que aparecen en el código y en las herramientas.

## Conceptos

- **issue**: problema o tarea registrada en un proyecto.
- **deprecated**: sigue funcionando, pero se va a retirar.
- **to deploy**: poner una versión en funcionamiento.

La explicación completa, con ejemplos, está en el documento de la lección.
"#,
        concepts: &["issue", "deprecated", "to deploy"],
        order_index: 49,
        estimated_minutes: 5,
        questions: &[
            QuestionSeed {
                prompt: "¿Qué significa que una función esté `deprecated`?",
                options: &[
                    "Que se va a retirar y conviene no usarla",
                    "Que está rota",
                    "Que es nueva",
                ],
                correct_index: 0,
                explanation: "Todavía funciona, pero hay que sustituirla.",
            },
            QuestionSeed {
                prompt: "¿Qué es un `workaround`?",
                options: &[
                    "Una rama",
                    "Un turno de trabajo",
                    "Una solución provisional",
                ],
                correct_index: 2,
                explanation: "Evita el problema sin arreglar la causa.",
            },
            QuestionSeed {
                prompt: "¿Cómo se llama `_` en inglés?",
                options: &["dash", "underscore", "slash"],
                correct_index: 1,
                explanation: "`Dash` es el guion.",
            },
        ],
    },
    LessonSeed {
        path_slug: CONCEPTS,
        slug: "ingles-leer-errores",
        title: "Leer errores y documentación",
        summary: "Entender un mensaje de error y las instrucciones de una guía.",
        content_md: r#"# Leer errores y documentación

Entender un mensaje de error y las instrucciones de una guía.

## Conceptos

- **must / should / may**: obligatorio, recomendado y opcional en la documentación.
- **unable to**: no se pudo, forma habitual en los errores.
- **such as**: por ejemplo.

La explicación completa, con ejemplos, está en el documento de la lección.
"#,
        concepts: &["must / should / may", "unable to", "such as"],
        order_index: 50,
        estimated_minutes: 5,
        questions: &[
            QuestionSeed {
                prompt: "¿Qué indica `should` en una guía?",
                options: &["Una obligación", "Una recomendación", "Una prohibición"],
                correct_index: 1,
                explanation: "Lo obligatorio va con `must`.",
            },
            QuestionSeed {
                prompt: "¿Qué significa `Otherwise, the build fails`?",
                options: &[
                    "De lo contrario, la compilación falla",
                    "Además, la compilación falla",
                    "Por eso la compilación falla",
                ],
                correct_index: 0,
                explanation: "`Otherwise` presenta qué pasa si no se cumple.",
            },
            QuestionSeed {
                prompt: "`Unable to open file`:",
                options: &[
                    "El archivo no se debe abrir",
                    "El archivo está abierto",
                    "No se pudo abrir el archivo",
                ],
                correct_index: 2,
                explanation: "`Unable to` indica que no fue posible.",
            },
        ],
    },
    LessonSeed {
        path_slug: CONCEPTS,
        slug: "ingles-escribir-equipo",
        title: "Commits, issues y mensajes",
        summary: "Escribir en inglés a tu equipo, corto y claro.",
        content_md: r#"# Commits, issues y mensajes

Escribir en inglés a tu equipo, corto y claro.

## Conceptos

- **imperativo en commits**: `Add login page`, no `Added`.
- **steps to reproduce**: pasos para repetir un fallo.
- **LGTM**: `looks good to me`: visto bueno en una revisión.

La explicación completa, con ejemplos, está en el documento de la lección.
"#,
        concepts: &["imperativo en commits", "steps to reproduce", "LGTM"],
        order_index: 51,
        estimated_minutes: 5,
        questions: &[
            QuestionSeed {
                prompt: "¿Qué título de commit sigue la costumbre?",
                options: &[
                    "Fix typo in README",
                    "Fixed a typo in README.",
                    "Fixing typos",
                ],
                correct_index: 0,
                explanation: "Imperativo y sin punto final.",
            },
            QuestionSeed {
                prompt: "¿Qué va en `Steps to reproduce`?",
                options: &[
                    "La solución",
                    "El resultado esperado",
                    "Lo que hay que hacer para ver el fallo",
                ],
                correct_index: 2,
                explanation: "Sirve para que otra persona repita el problema.",
            },
            QuestionSeed {
                prompt: "¿Qué significa `I'll get back to you`?",
                options: &[
                    "Volveré contigo",
                    "Te responderé más tarde",
                    "Te devolveré el código",
                ],
                correct_index: 1,
                explanation: "Es una promesa de respuesta.",
            },
        ],
    },
    LessonSeed {
        path_slug: CONCEPTS,
        slug: "ingles-reuniones",
        title: "Hablar en una reunión",
        summary: "La reunión diaria, dar tu opinión y pedir que repitan.",
        content_md: r#"# Hablar en una reunión

La reunión diaria, dar tu opinión y pedir que repitan.

## Conceptos

- **stand-up**: reunión breve diaria del equipo.
- **blocked**: no puedes avanzar por algo que no depende de ti.
- **on the same page**: con la misma idea, de acuerdo.

La explicación completa, con ejemplos, está en el documento de la lección.
"#,
        concepts: &["stand-up", "blocked", "on the same page"],
        order_index: 52,
        estimated_minutes: 5,
        questions: &[
            QuestionSeed {
                prompt: "¿Cómo dices «Tengo una duda» sobre la tarea?",
                options: &["I have a doubt", "I have a question", "I am a doubt"],
                correct_index: 1,
                explanation: "`Doubt` expresa desconfianza, no una consulta.",
            },
            QuestionSeed {
                prompt: "¿Qué significa `I'm blocked`?",
                options: &[
                    "No puedo avanzar por algo externo",
                    "Estoy ocupado",
                    "He terminado",
                ],
                correct_index: 0,
                explanation: "Sirve para pedir ayuda al equipo.",
            },
            QuestionSeed {
                prompt: "¿Qué tiempo se usa para lo que hiciste ayer?",
                options: &["Presente perfecto", "Presente simple", "Pasado simple"],
                correct_index: 2,
                explanation: "`Yesterday` es un momento terminado.",
            },
        ],
    },
    LessonSeed {
        path_slug: CONCEPTS,
        slug: "ingles-entrevista",
        title: "Una entrevista de trabajo",
        summary: "Presentarte, contar un proyecto y responder con ejemplos.",
        content_md: r#"# Una entrevista de trabajo

Presentarte, contar un proyecto y responder con ejemplos.

## Conceptos

- **Tell me about yourself**: pide un resumen profesional de un minuto.
- **STAR**: situación, tarea, acción y resultado: orden para contar un ejemplo.
- **strength / weakness**: punto fuerte y punto débil.

La explicación completa, con ejemplos, está en el documento de la lección.
"#,
        concepts: &["Tell me about yourself", "STAR", "strength / weakness"],
        order_index: 53,
        estimated_minutes: 5,
        questions: &[
            QuestionSeed {
                prompt: "¿Qué se responde a `Tell me about yourself`?",
                options: &[
                    "Un resumen profesional breve",
                    "La vida desde la infancia",
                    "Las aficiones",
                ],
                correct_index: 0,
                explanation: "Presente, experiencia y lo que buscas.",
            },
            QuestionSeed {
                prompt: "«Tengo tres años de experiencia».",
                options: &[
                    "I am three years of experience",
                    "I have three years old of experience",
                    "I have three years of experience",
                ],
                correct_index: 2,
                explanation: "La experiencia sí se «tiene».",
            },
            QuestionSeed {
                prompt: "¿Qué significa `degree`?",
                options: &["Trayectoria laboral", "Carrera universitaria", "Puesto"],
                correct_index: 1,
                explanation: "La trayectoria es `career`.",
            },
        ],
    },
];
