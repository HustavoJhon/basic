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
        slug: "ingles-v-familia",
        title: "La familia y las personas",
        summary: "Nombrar a tu familia y a la gente que te rodea.",
        content_md: r#"# La familia y las personas

Nombrar a tu familia y a la gente que te rodea.

## Conceptos

- **parents**: los padres; los parientes en general son `relatives`.
- **in-law**: familia política: `mother-in-law` es suegra.
- **sibling**: hermano o hermana, sin decir cuál.

La explicación completa, con ejemplos, está en el documento de la lección.
"#,
        concepts: &["parents", "in-law", "sibling"],
        order_index: 10,
        estimated_minutes: 5,
        questions: &[
            QuestionSeed {
                prompt: "¿Cómo dices «mis padres»?",
                options: &["my fathers", "my parents", "my relatives"],
                correct_index: 1,
                explanation: "`Relatives` son los parientes.",
            },
            QuestionSeed {
                prompt: "El hijo de tu tía es tu...",
                options: &["cousin", "nephew", "uncle"],
                correct_index: 0,
                explanation: "`Cousin` vale para primo y prima.",
            },
            QuestionSeed {
                prompt: "¿Qué es una `mother-in-law`?",
                options: &["La madrastra", "La abogada de la familia", "La suegra"],
                correct_index: 2,
                explanation: "`In-law` es familia por matrimonio.",
            },
        ],
    },
    LessonSeed {
        path_slug: CONCEPTS,
        slug: "ingles-v-casa",
        title: "La casa y los muebles",
        summary: "Las habitaciones, los muebles y las cosas de casa.",
        content_md: r#"# La casa y los muebles

Las habitaciones, los muebles y las cosas de casa.

## Conceptos

- **home / house**: `home` es el hogar; `house`, el edificio.
- **furniture**: los muebles; es incontable: `a piece of furniture`.
- **upstairs / downstairs**: arriba y abajo, en otro piso de la casa.

La explicación completa, con ejemplos, está en el documento de la lección.
"#,
        concepts: &["home / house", "furniture", "upstairs / downstairs"],
        order_index: 11,
        estimated_minutes: 5,
        questions: &[
            QuestionSeed {
                prompt: "¿Cuál es correcta?",
                options: &[
                    "The furniture is old",
                    "The furnitures are old",
                    "A furniture is old",
                ],
                correct_index: 0,
                explanation: "`Furniture` no se cuenta ni tiene plural.",
            },
            QuestionSeed {
                prompt: "¿Dónde duermes?",
                options: &["In the kitchen", "On the roof", "In the bedroom"],
                correct_index: 2,
                explanation: "`Bed` es cama y `room`, habitación.",
            },
            QuestionSeed {
                prompt: "«Estoy en casa».",
                options: &["I'm in house", "I'm at home", "I'm on home"],
                correct_index: 1,
                explanation: "Es una expresión fija, sin artículo.",
            },
        ],
    },
    LessonSeed {
        path_slug: CONCEPTS,
        slug: "ingles-v-comida",
        title: "Comida y bebida",
        summary: "Alimentos, bebidas y comidas del día.",
        content_md: r#"# Comida y bebida

Alimentos, bebidas y comidas del día.

## Conceptos

- **meal**: una comida del día; `food` es el alimento en general.
- **breakfast, lunch, dinner**: desayuno, almuerzo y cena; van sin artículo.
- **a slice of / a glass of**: una rebanada de, un vaso de: así se cuenta lo incontable.

La explicación completa, con ejemplos, está en el documento de la lección.
"#,
        concepts: &[
            "meal",
            "breakfast, lunch, dinner",
            "a slice of / a glass of",
        ],
        order_index: 12,
        estimated_minutes: 5,
        questions: &[
            QuestionSeed {
                prompt: "¿Cómo se llama la carne de vaca?",
                options: &["pork", "beef", "cow"],
                correct_index: 1,
                explanation: "`Cow` es el animal vivo.",
            },
            QuestionSeed {
                prompt: "¿Cuál es correcta?",
                options: &["a slice of bread", "a bread", "one breads"],
                correct_index: 0,
                explanation: "El pan es incontable en inglés.",
            },
            QuestionSeed {
                prompt: "¿Qué es `dinner`?",
                options: &["El desayuno", "La merienda", "La cena"],
                correct_index: 2,
                explanation: "Es la comida principal de la noche.",
            },
        ],
    },
    LessonSeed {
        path_slug: CONCEPTS,
        slug: "ingles-v-ropa",
        title: "Ropa y colores",
        summary: "Qué llevas puesto, de qué color y de qué talla.",
        content_md: r#"# Ropa y colores

Qué llevas puesto, de qué color y de qué talla.

## Conceptos

- **wear**: llevar puesto; `carry` es llevar en la mano.
- **clothes**: la ropa; siempre es plural: `My clothes are wet`.
- **a pair of**: un par de: `a pair of trousers` es un solo pantalón.

La explicación completa, con ejemplos, está en el documento de la lección.
"#,
        concepts: &["wear", "clothes", "a pair of"],
        order_index: 13,
        estimated_minutes: 5,
        questions: &[
            QuestionSeed {
                prompt: "«Ella lleva un vestido rojo».",
                options: &[
                    "She is wearing a red dress",
                    "She is carrying a red dress",
                    "She is using a red dress",
                ],
                correct_index: 0,
                explanation: "`Wear` es llevar puesto.",
            },
            QuestionSeed {
                prompt: "¿Cuál es correcta?",
                options: &[
                    "My clothes is dirty",
                    "My clothe is dirty",
                    "My clothes are dirty",
                ],
                correct_index: 2,
                explanation: "`Clothes` siempre es plural.",
            },
            QuestionSeed {
                prompt: "¿Qué te pones en las manos cuando hace frío?",
                options: &["socks", "gloves", "boots"],
                correct_index: 1,
                explanation: "`Socks` son calcetines y `boots`, botas.",
            },
        ],
    },
    LessonSeed {
        path_slug: CONCEPTS,
        slug: "ingles-v-cuerpo",
        title: "El cuerpo y la salud",
        summary: "Partes del cuerpo y cómo decir qué te duele.",
        content_md: r#"# El cuerpo y la salud

Partes del cuerpo y cómo decir qué te duele.

## Conceptos

- **my, no the**: el cuerpo lleva posesivo: `I broke my arm`.
- **-ache**: dolor continuo: `headache`, `toothache`, `stomach ache`.
- **hurt**: doler: `My back hurts`.

La explicación completa, con ejemplos, está en el documento de la lección.
"#,
        concepts: &["my, no the", "-ache", "hurt"],
        order_index: 14,
        estimated_minutes: 5,
        questions: &[
            QuestionSeed {
                prompt: "«Me duele la espalda».",
                options: &["The back hurts me", "My back hurts", "I hurt the back"],
                correct_index: 1,
                explanation: "La parte del cuerpo es el sujeto y lleva posesivo.",
            },
            QuestionSeed {
                prompt: "¿Qué tienes si te duele la cabeza?",
                options: &["a headache", "a toothache", "a cough"],
                correct_index: 0,
                explanation: "`Toothache` es dolor de muelas.",
            },
            QuestionSeed {
                prompt: "¿Qué son los `toes`?",
                options: &["Los dedos de la mano", "Los talones", "Los dedos del pie"],
                correct_index: 2,
                explanation: "Los de la mano son `fingers`.",
            },
        ],
    },
    LessonSeed {
        path_slug: CONCEPTS,
        slug: "ingles-v-ciudad",
        title: "La ciudad",
        summary: "Edificios, calles y transporte.",
        content_md: r#"# La ciudad

Edificios, calles y transporte.

## Conceptos

- **on foot**: a pie; los demás medios llevan `by`: `by bus`.
- **square**: plaza; no se confunde con `place`, lugar.
- **downtown**: el centro, en EE. UU.; en el Reino Unido, `city centre`.

La explicación completa, con ejemplos, está en el documento de la lección.
"#,
        concepts: &["on foot", "square", "downtown"],
        order_index: 15,
        estimated_minutes: 5,
        questions: &[
            QuestionSeed {
                prompt: "¿Dónde compras el pan?",
                options: &["In a bakery", "In a library", "In a museum"],
                correct_index: 0,
                explanation: "`Bake` es hornear.",
            },
            QuestionSeed {
                prompt: "¿Cómo se dice «a pie»?",
                options: &["by foot", "in foot", "on foot"],
                correct_index: 2,
                explanation: "Es la excepción: los vehículos llevan `by`.",
            },
            QuestionSeed {
                prompt: "¿Qué es un `traffic light`?",
                options: &["Un atasco", "Un semáforo", "Una farola"],
                correct_index: 1,
                explanation: "Un atasco es `traffic jam`.",
            },
        ],
    },
    LessonSeed {
        path_slug: CONCEPTS,
        slug: "ingles-v-clima",
        title: "El tiempo y la naturaleza",
        summary: "El clima, las estaciones y el paisaje.",
        content_md: r#"# El tiempo y la naturaleza

El clima, las estaciones y el paisaje.

## Conceptos

- **it**: el tiempo siempre lleva `it`: `It is sunny`.
- **weather**: el tiempo que hace; `time` es el de reloj.
- **-y**: convierte el nombre en adjetivo: `rain`, `rainy`.

La explicación completa, con ejemplos, está en el documento de la lección.
"#,
        concepts: &["it", "weather", "-y"],
        order_index: 16,
        estimated_minutes: 5,
        questions: &[
            QuestionSeed {
                prompt: "«Hace sol».",
                options: &["It makes sun", "It's sunny", "Is sun"],
                correct_index: 1,
                explanation: "El tiempo se expresa con `it is` y un adjetivo.",
            },
            QuestionSeed {
                prompt: "¿Qué estación viene tras el invierno?",
                options: &["spring", "autumn", "summer"],
                correct_index: 0,
                explanation: "El orden es `winter`, `spring`, `summer`, `autumn`.",
            },
            QuestionSeed {
                prompt: "¿Qué pregunta `What's the weather like?`",
                options: &["Qué hora es", "Qué te gusta", "Qué tiempo hace"],
                correct_index: 2,
                explanation: "`Weather` es el tiempo atmosférico.",
            },
        ],
    },
    LessonSeed {
        path_slug: CONCEPTS,
        slug: "ingles-v-verbos",
        title: "Verbos de todos los días",
        summary: "Los verbos que más vas a usar.",
        content_md: r#"# Verbos de todos los días

Los verbos que más vas a usar.

## Conceptos

- **make / do**: `make` crea algo; `do` es una actividad: `do sport`.
- **bring / take**: traer hacia aquí y llevar hacia allá.
- **listen to**: escuchar algo siempre lleva `to`.

La explicación completa, con ejemplos, está en el documento de la lección.
"#,
        concepts: &["make / do", "bring / take", "listen to"],
        order_index: 17,
        estimated_minutes: 5,
        questions: &[
            QuestionSeed {
                prompt: "¿Cuál es correcta?",
                options: &["I listen to music", "I listen music", "I listen at music"],
                correct_index: 0,
                explanation: "`Listen` lleva `to` delante de lo que se escucha.",
            },
            QuestionSeed {
                prompt: "¿Qué es lo contrario de `buy`?",
                options: &["pay", "send", "sell"],
                correct_index: 2,
                explanation: "`Pay` es pagar.",
            },
            QuestionSeed {
                prompt: "«Hacer una pregunta».",
                options: &["make a question", "ask a question", "do a question"],
                correct_index: 1,
                explanation: "Las preguntas «se preguntan».",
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
        order_index: 18,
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
        order_index: 19,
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
        order_index: 20,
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
        order_index: 21,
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
        order_index: 22,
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
        order_index: 23,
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
        order_index: 24,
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
        order_index: 25,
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
        order_index: 26,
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
        order_index: 27,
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
        order_index: 28,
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
        order_index: 29,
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
        order_index: 30,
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
        slug: "ingles-r-lunes",
        title: "El lunes de Emma",
        summary: "Una rutina de trabajo, en presente simple.",
        content_md: r#"# El lunes de Emma

Emma is a nurse. She lives in a small flat near the hospital. On Mondays she gets up at six
o'clock, because her work starts at seven. She doesn't like mornings, so her first word of the
day is always "coffee".

She usually walks to work. On her way, she buys a sandwich in a bakery. The baker is an old man
called Peter. He knows all his customers by name.

At the hospital, Emma looks after ten patients. The work is hard, but she loves it. She
finishes at three and goes home. In the evening she cooks and calls her sister.

However, this Monday is different. Emma opens her eyes and looks at the clock. It is nine
o'clock! She jumps out of bed, and then she remembers: today is a holiday.

## Palabras del texto

- **flat**: piso, apartamento
- **customer**: cliente
- **look after**: cuidar
- **clock**: reloj de pared o de mesa
- **holiday**: día festivo
"#,
        concepts: &["however", "on her way", "to be late"],
        order_index: 31,
        estimated_minutes: 5,
        questions: &[
            QuestionSeed {
                prompt: "What is Emma's job?",
                options: &["She is a nurse", "She is a baker", "She is a doctor"],
                correct_index: 0,
                explanation: "La primera frase lo dice: `Emma is a nurse`.",
            },
            QuestionSeed {
                prompt: "How does she usually go to work?",
                options: &["By bus", "By car", "On foot"],
                correct_index: 2,
                explanation: "`She usually walks to work`: va andando.",
            },
            QuestionSeed {
                prompt: "Why does she get up at six?",
                options: &[
                    "Because she likes mornings",
                    "Because her work starts at seven",
                    "Because the bakery opens then",
                ],
                correct_index: 1,
                explanation: "No le gustan las mañanas; es por el horario.",
            },
            QuestionSeed {
                prompt: "Why is this Monday different?",
                options: &[
                    "She is ill",
                    "She doesn't have to work",
                    "Peter is not in the bakery",
                ],
                correct_index: 1,
                explanation: "Es `a holiday`, un día festivo.",
            },
        ],
    },
    LessonSeed {
        path_slug: CONCEPTS,
        slug: "ingles-r-gato",
        title: "El gato del tercer piso",
        summary: "Descripciones, lugares y there is.",
        content_md: r#"# El gato del tercer piso

There is a gray cat in our building. He is big, quiet and a little fat. Nobody knows his real
name.

In the morning he sits on the stairs. Mrs. Green, on the first floor, gives him milk and calls
him Prince. At noon he is under the table in Tom's kitchen, on the second floor. Tom gives him
fish and calls him Tiger. In the evening he sleeps on my sofa. I give him chicken and call him
Smoke.

One day there is a note on the front door. It says: "Please don't feed my cat. He is on a diet.
His name is Lucky, and he lives on the third floor."

Now we all understand why he is so happy.

## Palabras del texto

- **building**: edificio
- **a little**: un poco
- **feed**: dar de comer
- **be on a diet**: estar a dieta
- **front door**: puerta de entrada
"#,
        concepts: &["there is / there are", "belong to", "knock on"],
        order_index: 32,
        estimated_minutes: 5,
        questions: &[
            QuestionSeed {
                prompt: "How many people give food to the cat, apart from his owner?",
                options: &["Three", "Two", "Four"],
                correct_index: 0,
                explanation: "La señora Green, Tom y quien cuenta la historia.",
            },
            QuestionSeed {
                prompt: "Where is the cat at noon?",
                options: &["On the stairs", "On a sofa", "In Tom's kitchen"],
                correct_index: 2,
                explanation: "`At noon` es a mediodía.",
            },
            QuestionSeed {
                prompt: "What does the note ask?",
                options: &[
                    "Not to give him food",
                    "To give him fish",
                    "To find the cat",
                ],
                correct_index: 0,
                explanation: "`Don't feed my cat` significa «no le den de comer».",
            },
            QuestionSeed {
                prompt: "What is his real name?",
                options: &["Prince", "Smoke", "Lucky"],
                correct_index: 2,
                explanation: "Los otros nombres se los pusieron los vecinos.",
            },
        ],
    },
    LessonSeed {
        path_slug: CONCEPTS,
        slug: "ingles-r-restaurante",
        title: "Cena para dos",
        summary: "Un diálogo en un restaurante.",
        content_md: r#"# Cena para dos

"Good evening. Do you have a reservation?"

"Yes, a table for two. The name is Martin."

"Follow me, please. Here is the menu."

"Are you ready to order?"

"I'd like the tomato soup and the fish, please."

"And for you, madam?"

"Is there any cheese in the salad? I'm allergic to milk."

"Yes, there is, but we can make it without cheese."

"Perfect. I'll have the salad, then."

"Anything to drink?"

"A bottle of water, please."

An hour later, the waiter comes back.

"Is everything all right?"

"Yes, it's delicious. Can we have the bill, please?"

"Of course. Cash or card?"

Mr. Martin puts his hand in his pocket and turns white.

"Darling," he says, "do you have your wallet?"

## Palabras del texto

- **reservation**: reserva
- **order**: pedir en un restaurante
- **waiter**: camarero
- **bill**: cuenta
- **wallet**: cartera
"#,
        concepts: &["I'd like", "bill", "I'm allergic to"],
        order_index: 33,
        estimated_minutes: 5,
        questions: &[
            QuestionSeed {
                prompt: "What can't the woman eat?",
                options: &["Fish", "Cheese", "Tomatoes"],
                correct_index: 1,
                explanation: "Tiene alergia a la leche, y el queso la lleva.",
            },
            QuestionSeed {
                prompt: "What do they drink?",
                options: &["Wine", "Water", "Juice"],
                correct_index: 1,
                explanation: "Piden `a bottle of water`.",
            },
            QuestionSeed {
                prompt: "What does \"Can we have the bill?\" mean?",
                options: &[
                    "They want to pay",
                    "They want more food",
                    "They want the menu again",
                ],
                correct_index: 0,
                explanation: "`Bill` es la cuenta.",
            },
            QuestionSeed {
                prompt: "What is the problem at the end?",
                options: &[
                    "The food is cold",
                    "The restaurant doesn't take cards",
                    "He can't find his wallet",
                ],
                correct_index: 2,
                explanation: "Se pone blanco y pregunta por la cartera de ella.",
            },
        ],
    },
    LessonSeed {
        path_slug: CONCEPTS,
        slug: "ingles-r-correo",
        title: "Un correo desde Dublín",
        summary: "Un correo informal sobre una estancia en el extranjero.",
        content_md: r#"# Un correo desde Dublín

Hi Laura,

How are you? I'm in Dublin! I'm staying with a host family for a month. They are very kind, but
they speak really fast. I smile and say "yes" to everything. That is why I now have a piano
lesson on Fridays.

My school is in the city center. There are twelve students in my class, from nine countries. We
only have one language in common, so we have to speak English. It's the best exercise.

The weather is a bit crazy. It rains, then it's sunny, then it rains again. I always carry an
umbrella.

I miss the food at home, and I miss you too. I can't wait to see you!

Love, Marta

## Palabras del texto

- **stay with**: alojarse en casa de
- **smile**: sonreír
- **in common**: en común
- **umbrella**: paraguas
- **miss**: echar de menos
"#,
        concepts: &["miss", "host family", "can't wait to"],
        order_index: 34,
        estimated_minutes: 5,
        questions: &[
            QuestionSeed {
                prompt: "Why does Marta have piano lessons?",
                options: &[
                    "She said \"yes\" without understanding",
                    "She loves music",
                    "Her school gives them",
                ],
                correct_index: 0,
                explanation: "Dice que sí a todo, porque hablan muy rápido.",
            },
            QuestionSeed {
                prompt: "Why do the students speak English together?",
                options: &[
                    "The teacher listens to them",
                    "They are all from Ireland",
                    "It's their only common language",
                ],
                correct_index: 2,
                explanation: "`We only have one language in common`.",
            },
            QuestionSeed {
                prompt: "What does \"I miss you\" mean?",
                options: &["Te perdí", "Te echo de menos", "Te confundí"],
                correct_index: 1,
                explanation: "`Miss` también es perder un tren, pero no aquí.",
            },
            QuestionSeed {
                prompt: "What is the weather like?",
                options: &["It is always sunny", "It changes all the time", "It snows"],
                correct_index: 1,
                explanation: "Llueve, hace sol y vuelve a llover.",
            },
        ],
    },
    LessonSeed {
        path_slug: CONCEPTS,
        slug: "ingles-r-mercado",
        title: "El mercado del sábado",
        summary: "Compras, precios y cantidades.",
        content_md: r#"# El mercado del sábado

Every Saturday, Omar goes to the market with a list. Today he needs eggs, onions and a kilo of
tomatoes. He has twenty dollars and no more.

"How much are the tomatoes?" he asks.

"Three dollars a kilo," says the woman.

"That's a bit expensive."

"They are from my own garden. Try one."

Omar tries one. It is sweet and still warm from the sun.

"I'll take two kilos," he says.

Next to her there is a boy with some old books. Omar doesn't need any books. He looks at them
for half an hour.

At one o'clock he comes home.

"Where are the eggs?" asks his wife.

Omar puts two kilos of tomatoes and five books on the table.

"We can read about eggs," he says.

## Palabras del texto

- **own**: propio
- **garden**: jardín, huerto
- **sweet**: dulce
- **warm**: caliente, templado
- **half an hour**: media hora
"#,
        concepts: &["how much", "cheap / expensive", "a kilo of"],
        order_index: 35,
        estimated_minutes: 5,
        questions: &[
            QuestionSeed {
                prompt: "How much does Omar pay for the tomatoes?",
                options: &["Six dollars", "Three dollars", "Twenty dollars"],
                correct_index: 0,
                explanation: "Compra dos kilos, a tres dólares el kilo.",
            },
            QuestionSeed {
                prompt: "Why does he buy two kilos?",
                options: &[
                    "Because they are cheap",
                    "Because they are on his list",
                    "Because they taste good",
                ],
                correct_index: 2,
                explanation: "En la lista ponía un kilo; cambia de idea al probarlos.",
            },
            QuestionSeed {
                prompt: "What does he forget?",
                options: &["The eggs", "The tomatoes", "His money"],
                correct_index: 0,
                explanation: "Es lo que pregunta su mujer.",
            },
            QuestionSeed {
                prompt: "Why doesn't he have money for eggs, probably?",
                options: &[
                    "The eggs are expensive",
                    "He loses his money",
                    "He buys five books",
                ],
                correct_index: 2,
                explanation: "El texto no lo dice, pero vuelve con cinco libros.",
            },
        ],
    },
    LessonSeed {
        path_slug: CONCEPTS,
        slug: "ingles-r-vecina",
        title: "La nueva vecina",
        summary: "Personas, gustos y primeras impresiones.",
        content_md: r#"# La nueva vecina

Daniel works at home, and he likes silence. His new neighbor, Rosa, plays the drums.

On Monday she plays for two hours. On Tuesday Daniel writes a letter: "Dear neighbor, the wall
is very thin." He doesn't send it, because he is shy. On Wednesday he buys headphones.

On Thursday somebody knocks on his door. It's Rosa, with a chocolate cake.

"Hi! I'm sorry about the noise," she says.

"What time do you finish work?"

"At five," says Daniel.

"Great. I can start at six."

Now Daniel works in silence until five. At six he takes off his headphones and listens. Rosa is
really good. Sometimes he even dances, but the wall is thin, so he dances quietly.

## Palabras del texto

- **drums**: batería
- **thin**: fino, delgado
- **shy**: tímido
- **headphones**: auriculares
- **noise**: ruido
"#,
        concepts: &["on the other side", "too", "borrow"],
        order_index: 36,
        estimated_minutes: 5,
        questions: &[
            QuestionSeed {
                prompt: "Why doesn't Daniel send the letter?",
                options: &[
                    "He likes the noise",
                    "He is shy",
                    "He doesn't know her address",
                ],
                correct_index: 1,
                explanation: "`He doesn't send it, because he is shy`.",
            },
            QuestionSeed {
                prompt: "What does Rosa bring?",
                options: &["Headphones", "A cake", "A letter"],
                correct_index: 1,
                explanation: "Trae `a chocolate cake` para disculparse.",
            },
            QuestionSeed {
                prompt: "When does Rosa play now?",
                options: &["After six", "Before five", "In the morning"],
                correct_index: 0,
                explanation: "Empieza cuando él ya ha terminado de trabajar.",
            },
            QuestionSeed {
                prompt: "How does Daniel feel about the music at the end?",
                options: &["He hates it", "He doesn't hear it", "He enjoys it"],
                correct_index: 2,
                explanation: "Se quita los auriculares, escucha e incluso baila.",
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
        order_index: 37,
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
        order_index: 38,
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
        order_index: 39,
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
        order_index: 40,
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
        order_index: 41,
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
        order_index: 42,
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
        order_index: 43,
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
        order_index: 44,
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
        order_index: 45,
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
        order_index: 46,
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
        order_index: 47,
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
        slug: "ingles-v-viajes",
        title: "Viajes y aeropuertos",
        summary: "Billetes, maletas, hoteles y retrasos.",
        content_md: r#"# Viajes y aeropuertos

Billetes, maletas, hoteles y retrasos.

## Conceptos

- **trip / travel / journey**: `trip` es un viaje concreto; `travel`, viajar; `journey`, el trayecto.
- **luggage**: equipaje; es incontable: `two pieces of luggage`.
- **boarding pass**: tarjeta de embarque.

La explicación completa, con ejemplos, está en el documento de la lección.
"#,
        concepts: &["trip / travel / journey", "luggage", "boarding pass"],
        order_index: 48,
        estimated_minutes: 5,
        questions: &[
            QuestionSeed {
                prompt: "Llegas tarde y el avión se va sin ti.",
                options: &["I lost my flight", "I missed my flight", "I left my flight"],
                correct_index: 1,
                explanation: "Los transportes se «pierden» con `miss`.",
            },
            QuestionSeed {
                prompt: "¿Qué es un `round trip`?",
                options: &[
                    "Un viaje de ida y vuelta",
                    "Un viaje en círculo",
                    "Un viaje corto",
                ],
                correct_index: 0,
                explanation: "Solo ida es `one-way`.",
            },
            QuestionSeed {
                prompt: "¿Cuál es correcta?",
                options: &[
                    "How many luggages do you have?",
                    "How many luggage do you have?",
                    "How much luggage do you have?",
                ],
                correct_index: 2,
                explanation: "`Luggage` es incontable.",
            },
        ],
    },
    LessonSeed {
        path_slug: CONCEPTS,
        slug: "ingles-v-compras",
        title: "Compras y dinero",
        summary: "Pagar, devolver y hablar de precios.",
        content_md: r#"# Compras y dinero

Pagar, devolver y hablar de precios.

## Conceptos

- **sale**: rebajas; `for sale` es «en venta».
- **receipt**: recibo; la p no se pronuncia.
- **afford**: poder permitirse: `I can't afford it`.

La explicación completa, con ejemplos, está en el documento de la lección.
"#,
        concepts: &["sale", "receipt", "afford"],
        order_index: 49,
        estimated_minutes: 5,
        questions: &[
            QuestionSeed {
                prompt: "«No me lo puedo permitir».",
                options: &["I can't afford it", "I can't permit it", "I can't allow it"],
                correct_index: 0,
                explanation: "`Afford` se refiere al dinero.",
            },
            QuestionSeed {
                prompt: "Quieres que te devuelvan el dinero. Pides...",
                options: &["a receipt", "a discount", "a refund"],
                correct_index: 2,
                explanation: "El `receipt` es el recibo que te pedirán.",
            },
            QuestionSeed {
                prompt: "¿Cuál es correcta?",
                options: &[
                    "She wins a good salary",
                    "She earns a good salary",
                    "She gains a good salary",
                ],
                correct_index: 1,
                explanation: "`Win` es para juegos y premios.",
            },
        ],
    },
    LessonSeed {
        path_slug: CONCEPTS,
        slug: "ingles-v-trabajo",
        title: "El trabajo y los estudios",
        summary: "Profesiones, oficina, estudios y horarios.",
        content_md: r#"# El trabajo y los estudios

Profesiones, oficina, estudios y horarios.

## Conceptos

- **work / job**: `work` es incontable; `a job` es un puesto.
- **to be fired**: ser despedido; `to quit` es irse uno mismo.
- **deadline**: fecha límite.

La explicación completa, con ejemplos, está en el documento de la lección.
"#,
        concepts: &["work / job", "to be fired", "deadline"],
        order_index: 50,
        estimated_minutes: 5,
        questions: &[
            QuestionSeed {
                prompt: "«Aprobé el examen».",
                options: &[
                    "I took the exam",
                    "I passed the exam",
                    "I approved the exam",
                ],
                correct_index: 1,
                explanation: "`Take an exam` solo dice que lo hiciste.",
            },
            QuestionSeed {
                prompt: "¿Qué significa `She quit`?",
                options: &[
                    "Dejó el trabajo por decisión propia",
                    "La despidieron",
                    "La ascendieron",
                ],
                correct_index: 0,
                explanation: "Si la despiden, `She was fired`.",
            },
            QuestionSeed {
                prompt: "¿Cuál es correcta?",
                options: &[
                    "I'm looking for a work",
                    "I'm looking for job",
                    "I'm looking for a job",
                ],
                correct_index: 2,
                explanation: "`Work` no se cuenta; `job`, sí.",
            },
        ],
    },
    LessonSeed {
        path_slug: CONCEPTS,
        slug: "ingles-v-emociones",
        title: "Emociones y carácter",
        summary: "Decir cómo te sientes y cómo es alguien.",
        content_md: r#"# Emociones y carácter

Decir cómo te sientes y cómo es alguien.

## Conceptos

- **feel**: sentirse; va con adjetivo: `I feel tired`.
- **get + adjetivo**: ponerse: `get angry`, enfadarse.
- **proud of**: orgulloso de; cada adjetivo tiene su preposición.

La explicación completa, con ejemplos, está en el documento de la lección.
"#,
        concepts: &["feel", "get + adjetivo", "proud of"],
        order_index: 51,
        estimated_minutes: 5,
        questions: &[
            QuestionSeed {
                prompt: "¿Cómo se dice que alguien es educado?",
                options: &["polite", "educated", "clever"],
                correct_index: 0,
                explanation: "`Educated` significa con estudios.",
            },
            QuestionSeed {
                prompt: "¿Cuál es correcta?",
                options: &[
                    "I'm worried for the exam",
                    "I'm worried of the exam",
                    "I'm worried about the exam",
                ],
                correct_index: 2,
                explanation: "`Worried` va con `about`.",
            },
            QuestionSeed {
                prompt: "¿Qué significa `get angry`?",
                options: &["Estar enfadado siempre", "Enfadarse", "Enfadar a otro"],
                correct_index: 1,
                explanation: "`Get` + adjetivo indica el cambio.",
            },
        ],
    },
    LessonSeed {
        path_slug: CONCEPTS,
        slug: "ingles-v-tecnologia",
        title: "Internet y aparatos",
        summary: "Usar el móvil y el ordenador en inglés.",
        content_md: r#"# Internet y aparatos

Usar el móvil y el ordenador en inglés.

## Conceptos

- **sign up / log in**: registrarse e iniciar sesión.
- **charge**: cargar la batería; también, cobrar.
- **screen**: pantalla.

La explicación completa, con ejemplos, está en el documento de la lección.
"#,
        concepts: &["sign up / log in", "charge", "screen"],
        order_index: 52,
        estimated_minutes: 5,
        questions: &[
            QuestionSeed {
                prompt: "Es tu primera vez en una web y creas una cuenta.",
                options: &["I log in", "I sign up", "I log out"],
                correct_index: 1,
                explanation: "Con la cuenta creada, `log in`.",
            },
            QuestionSeed {
                prompt: "¿Cómo se dice «carpeta»?",
                options: &["folder", "carpet", "file"],
                correct_index: 0,
                explanation: "`Carpet` es alfombra.",
            },
            QuestionSeed {
                prompt: "¿Qué significa `My phone is dead`?",
                options: &[
                    "Está roto para siempre",
                    "Está en silencio",
                    "Se ha quedado sin batería",
                ],
                correct_index: 2,
                explanation: "Es la forma habitual de decirlo.",
            },
        ],
    },
    LessonSeed {
        path_slug: CONCEPTS,
        slug: "ingles-v-ocio",
        title: "Tiempo libre",
        summary: "Deportes, aficiones y planes.",
        content_md: r#"# Tiempo libre

Deportes, aficiones y planes.

## Conceptos

- **play / go / do**: `play tennis`, `go swimming`, `do yoga`.
- **hang out**: pasar el rato con alguien.
- **spare time**: tiempo libre.

La explicación completa, con ejemplos, está en el documento de la lección.
"#,
        concepts: &["play / go / do", "hang out", "spare time"],
        order_index: 53,
        estimated_minutes: 5,
        questions: &[
            QuestionSeed {
                prompt: "Completa: `We ___ swimming on Sundays.`",
                options: &["go", "play", "do"],
                correct_index: 0,
                explanation: "Con las actividades en -ing se usa `go`.",
            },
            QuestionSeed {
                prompt: "«Te invito a un café».",
                options: &[
                    "I invite you a coffee",
                    "I pay you a coffee",
                    "I'll buy you a coffee",
                ],
                correct_index: 2,
                explanation: "`Invite` no indica que pagues.",
            },
            QuestionSeed {
                prompt: "¿Qué es `spare time`?",
                options: &["Tiempo perdido", "Tiempo libre", "Hora punta"],
                correct_index: 1,
                explanation: "La hora punta es `rush hour`.",
            },
        ],
    },
    LessonSeed {
        path_slug: CONCEPTS,
        slug: "ingles-v-animales",
        title: "Animales",
        summary: "Mascotas, granja y animales salvajes.",
        content_md: r#"# Animales

Mascotas, granja y animales salvajes.

## Conceptos

- **pet**: mascota; como verbo, acariciar.
- **wild**: salvaje, que vive en libertad.
- **bark / bite**: ladrar y morder.

La explicación completa, con ejemplos, está en el documento de la lección.
"#,
        concepts: &["pet", "wild", "bark / bite"],
        order_index: 54,
        estimated_minutes: 5,
        questions: &[
            QuestionSeed {
                prompt: "¿Cuál es el plural de `sheep`?",
                options: &["sheeps", "sheep", "sheepes"],
                correct_index: 1,
                explanation: "No cambia, como `fish`.",
            },
            QuestionSeed {
                prompt: "¿Qué significa `It's raining cats and dogs`?",
                options: &["Llueve muchísimo", "Hay muchos animales", "Llueve un poco"],
                correct_index: 0,
                explanation: "Es una frase hecha; no se traduce palabra por palabra.",
            },
            QuestionSeed {
                prompt: "¿Qué animal hace miel?",
                options: &["ant", "fly", "bee"],
                correct_index: 2,
                explanation: "`Honey` es miel.",
            },
        ],
    },
    LessonSeed {
        path_slug: CONCEPTS,
        slug: "ingles-v-describir",
        title: "Palabras para describir",
        summary: "Parejas de contrarios que sirven para casi todo.",
        content_md: r#"# Palabras para describir

Parejas de contrarios que sirven para casi todo.

## Conceptos

- **contrario**: aprender dos palabras opuestas juntas cuesta menos que por separado.
- **un-**: prefijo que niega: `happy`, `unhappy`.
- **-less**: sin: `useless`, inútil; `-ful` es lo contrario.

La explicación completa, con ejemplos, está en el documento de la lección.
"#,
        concepts: &["contrario", "un-", "-less"],
        order_index: 55,
        estimated_minutes: 5,
        questions: &[
            QuestionSeed {
                prompt: "¿Qué es lo contrario de `heavy`?",
                options: &["light", "weak", "empty"],
                correct_index: 0,
                explanation: "`Light` también es «luz» y «claro».",
            },
            QuestionSeed {
                prompt: "¿Qué significa `careless`?",
                options: &["Cuidadoso", "Tranquilo", "Descuidado"],
                correct_index: 2,
                explanation: "`-less` indica que falta.",
            },
            QuestionSeed {
                prompt: "`I hardly slept` significa que...",
                options: &[
                    "dormí profundamente",
                    "apenas dormí",
                    "dormí en un sitio duro",
                ],
                correct_index: 1,
                explanation: "`Hardly` equivale a «casi no».",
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
        order_index: 56,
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
        order_index: 57,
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
        order_index: 58,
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
        order_index: 59,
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
        order_index: 60,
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
        order_index: 61,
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
        order_index: 62,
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
        order_index: 63,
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
        order_index: 64,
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
        order_index: 65,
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
        slug: "ingles-r-maleta",
        title: "La maleta equivocada",
        summary: "Una historia en pasado sobre una confusión.",
        content_md: r#"# La maleta equivocada

Last summer I flew to Lisbon for a job interview. I was very nervous, so I didn't sleep on the
plane. When I arrived, I took my black suitcase and went straight to the hotel.

I opened it, and I couldn't believe my eyes. There were six pairs of red shoes, a wig and a big
plastic flower. It wasn't my suitcase.

I called the airport, but nobody answered. The interview was at nine the next morning. I had no
suit, no shirt and no time. In the end I went in my old jeans and told them the truth. The
three interviewers laughed for a long time.

When I came back to the hotel, a man was waiting for me. He was wearing my suit, and it was too
small for him.

"I'm a clown," he said.

"The children were a bit disappointed today."

I got the job. They said I was good at solving problems.

## Palabras del texto

- **wig**: peluca
- **straight**: directamente
- **suit**: traje
- **clown**: payaso
- **disappointed**: decepcionado
"#,
        concepts: &["by mistake", "turn out", "inside"],
        order_index: 66,
        estimated_minutes: 5,
        questions: &[
            QuestionSeed {
                prompt: "Why did he go to Lisbon?",
                options: &["On vacation", "For a job interview", "To work as a clown"],
                correct_index: 1,
                explanation: "`I flew to Lisbon for a job interview`.",
            },
            QuestionSeed {
                prompt: "What did he wear to the interview?",
                options: &["His old jeans", "A suit", "Red shoes"],
                correct_index: 0,
                explanation: "El traje estaba en la otra maleta.",
            },
            QuestionSeed {
                prompt: "How did the interviewers react?",
                options: &["They got angry", "They left", "They laughed"],
                correct_index: 2,
                explanation: "`Laughed` es el pasado de `laugh`, reír.",
            },
            QuestionSeed {
                prompt: "Why was the clown wearing a suit?",
                options: &[
                    "He had taken the wrong suitcase",
                    "He had an interview too",
                    "He preferred suits",
                ],
                correct_index: 0,
                explanation: "Cada uno se llevó la maleta del otro.",
            },
        ],
    },
    LessonSeed {
        path_slug: CONCEPTS,
        slug: "ingles-r-cartas",
        title: "Cartas a nadie",
        summary: "Una costumbre antigua y una respuesta inesperada.",
        content_md: r#"# Cartas a nadie

When I was a child, my grandfather used to write letters to nobody. He put them in bottles and
threw them into the sea. He wrote about small things: the weather, the garden, his dog.

"Why do you do it?" I asked him once.

"Because somebody might need a letter," he said.

He died when I was sixteen. Many years later, I was cleaning his house when the postman came.
He had an envelope from Iceland.

Inside there was a photo of an old woman with a bottle in her hand. "Dear friend," she wrote,
"I found your letter thirty years ago. My husband had just left, and I felt very alone. I read
about your garden every winter. I never replied because I was shy. I hope it isn't too late."

I sat down in his garden and wrote back.

## Palabras del texto

- **bottle**: botella
- **throw**: tirar, lanzar
- **envelope**: sobre
- **Iceland**: Islandia
- **write back**: contestar por escrito
"#,
        concepts: &["used to", "while", "reply"],
        order_index: 67,
        estimated_minutes: 5,
        questions: &[
            QuestionSeed {
                prompt: "What did the grandfather write about?",
                options: &["His problems", "Adventures at sea", "Everyday things"],
                correct_index: 2,
                explanation: "`Small things`: el tiempo, el jardín y el perro.",
            },
            QuestionSeed {
                prompt: "Where was the narrator when the letter arrived?",
                options: &["In Iceland", "In his grandfather's house", "On the beach"],
                correct_index: 1,
                explanation: "Estaba limpiando la casa de su abuelo.",
            },
            QuestionSeed {
                prompt: "Why was the letter important to the woman?",
                options: &[
                    "She knew the grandfather",
                    "She was lonely when she found it",
                    "It had money inside",
                ],
                correct_index: 1,
                explanation: "Su marido acababa de irse.",
            },
            QuestionSeed {
                prompt: "Why hadn't she replied before?",
                options: &[
                    "She was shy",
                    "She didn't have the address",
                    "She couldn't read it",
                ],
                correct_index: 0,
                explanation: "`I never replied because I was shy`.",
            },
        ],
    },
    LessonSeed {
        path_slug: CONCEPTS,
        slug: "ingles-r-dormir",
        title: "Por qué dormimos mal",
        summary: "Un artículo corto con consejos.",
        content_md: r#"# Por qué dormimos mal

Many adults don't sleep enough. Doctors usually recommend at least seven hours a night, but
work, screens and stress get in the way. After a bad night we are slower and less patient.

The good news is that small changes can help. First, try to go to bed at the same time every
day, even at weekends. Your body likes routine. Second, avoid coffee in the afternoon, because
its effects can last for hours. Third, keep your bedroom dark, quiet and cool.

And what if you can't sleep? You shouldn't stay in bed looking at the clock. Get up, read
something boring and go back when you feel tired. If the problem continues for weeks, talk to a
doctor.

Finally, put your phone in another room. It needs to sleep too.

## Palabras del texto

- **get in the way**: estorbar, impedir
- **avoid**: evitar
- **last**: durar
- **cool**: fresco
- **boring**: aburrido
"#,
        concepts: &["should", "instead of", "at least"],
        order_index: 68,
        estimated_minutes: 5,
        questions: &[
            QuestionSeed {
                prompt: "What does the text say about weekends?",
                options: &[
                    "You should sleep all day",
                    "You can drink more coffee",
                    "You should keep the same bedtime",
                ],
                correct_index: 2,
                explanation: "`Even at weekends` es «incluso los fines de semana».",
            },
            QuestionSeed {
                prompt: "Why should you avoid coffee in the afternoon?",
                options: &[
                    "Its effects last a long time",
                    "It is expensive",
                    "It makes you hungry",
                ],
                correct_index: 0,
                explanation: "`Last` aquí es un verbo: durar.",
            },
            QuestionSeed {
                prompt: "What should you do if you can't sleep?",
                options: &["Look at the clock", "Use your phone", "Get up and read"],
                correct_index: 2,
                explanation: "El texto desaconseja quedarse mirando el reloj.",
            },
            QuestionSeed {
                prompt: "When should you see a doctor?",
                options: &["After one bad night", "If it lasts for weeks", "Never"],
                correct_index: 1,
                explanation: "`If the problem continues for weeks`.",
            },
        ],
    },
    LessonSeed {
        path_slug: CONCEPTS,
        slug: "ingles-r-robot",
        title: "El robot que pedía perdón",
        summary: "Un cuento de ciencia ficción con condicionales.",
        content_md: r#"# El robot que pedía perdón

In our office there is a cleaning robot called Bob. He is supposed to clean the floor at night,
when everybody has gone home. But Bob has a problem: he can't see glass doors.

Every time he hits a door, he says, "I'm sorry." He says it about forty times a night.

One evening I was working late. I had made a terrible mistake that day. I had shouted at a
friend, and I hadn't said sorry. Bob hit the door next to my desk. "I'm sorry," he said, and he
tried another way.

I looked at him for a long time. If a machine could do it, I could do it too. As soon as I got
home, I called my friend.

The company wants to repair Bob next month. If I were the boss, I would leave him as he is.

## Palabras del texto

- **glass**: cristal
- **hit**: chocar con, golpear
- **shout at**: gritar a alguien
- **desk**: mesa de trabajo
- **repair**: reparar
"#,
        concepts: &["if + pasado", "as soon as", "be supposed to"],
        order_index: 69,
        estimated_minutes: 5,
        questions: &[
            QuestionSeed {
                prompt: "Why does Bob hit the doors?",
                options: &["He is angry", "He can't see glass", "He works too fast"],
                correct_index: 1,
                explanation: "`He can't see glass doors`.",
            },
            QuestionSeed {
                prompt: "What had the narrator done that day?",
                options: &[
                    "He had shouted at a friend",
                    "He had broken a door",
                    "He had lost his job",
                ],
                correct_index: 0,
                explanation: "`I had shouted at a friend`.",
            },
            QuestionSeed {
                prompt: "What did he learn from Bob?",
                options: &["To clean better", "To work at night", "To say sorry"],
                correct_index: 2,
                explanation: "Si una máquina sabe disculparse, él también.",
            },
            QuestionSeed {
                prompt: "What would he do if he were the boss?",
                options: &[
                    "He wouldn't repair Bob",
                    "He would buy a new robot",
                    "He would remove the doors",
                ],
                correct_index: 0,
                explanation: "`Leave him as he is` es dejarlo como está.",
            },
        ],
    },
    LessonSeed {
        path_slug: CONCEPTS,
        slug: "ingles-r-idioma",
        title: "Aprender un idioma de mayor",
        summary: "La experiencia de una estudiante de 71 años.",
        content_md: r#"# Aprender un idioma de mayor

Carmen is seventy-one, and she has been learning English for two years.

"My grandson lives in Boston," she explains.

"He speaks Spanish, but his little daughter doesn't. I wanted to tell her stories."

At first it was difficult. She forgot most of the words the next day, and she almost gave up.
Then a friend gave her some advice: learn less, but use it more.

Since then, Carmen has learned five new words a day. She writes a sentence with each one and
says it out loud.

"My cat has heard more English than most cats in Spain," she laughs.

She still makes mistakes, but she doesn't mind. Last month she visited Boston for the first
time. She told her great-granddaughter a story about a fox.

"Again!" said the girl when it finished.

"It was the best exam of my life," says Carmen.

## Palabras del texto

- **grandson**: nieto
- **great-granddaughter**: bisnieta
- **advice**: consejo
- **out loud**: en voz alta
- **mind**: importar, molestar
"#,
        concepts: &["for / since", "give up", "make progress"],
        order_index: 70,
        estimated_minutes: 5,
        questions: &[
            QuestionSeed {
                prompt: "Why did Carmen start learning English?",
                options: &[
                    "To find a job",
                    "To pass an exam",
                    "To talk to her great-granddaughter",
                ],
                correct_index: 2,
                explanation: "La niña no habla español.",
            },
            QuestionSeed {
                prompt: "What advice did her friend give her?",
                options: &["Study all day", "Learn less, use it more", "Move to Boston"],
                correct_index: 1,
                explanation: "`Learn less, but use it more`.",
            },
            QuestionSeed {
                prompt: "What does \"she doesn't mind\" mean?",
                options: &["No se acuerda", "No le importa", "No presta atención"],
                correct_index: 1,
                explanation: "`Mind` como verbo es importar o molestar.",
            },
            QuestionSeed {
                prompt: "Why was it \"the best exam\"?",
                options: &[
                    "The girl understood and wanted more",
                    "She got a certificate",
                    "Her cat was there",
                ],
                correct_index: 0,
                explanation: "La niña pidió que lo repitiera.",
            },
        ],
    },
    LessonSeed {
        path_slug: CONCEPTS,
        slug: "ingles-r-isla",
        title: "Un fin de semana sin internet",
        summary: "Un diario breve de tres días.",
        content_md: r#"# Un fin de semana sin internet

Friday. We have arrived at the island. The house is lovely, but there is no internet. My son
looked at me as if I had sold his bed. I told him that people used to live like this.

"How did they know the time?" he asked.

Saturday. It has rained all day. We have played cards, cooked and argued about a map. Nobody
could check who was right. In the evening the lights went out, so we told stories in the dark.
My daughter told the best one. I didn't know she was so funny.

Sunday. The sun came out at last. We walked around the island, and it took us only two hours.
On the boat home all our phones started ringing at the same time. I had a hundred and forty
messages. I realized that none of them was important.

## Palabras del texto

- **lovely**: precioso
- **argue**: discutir
- **check**: comprobar
- **go out**: apagarse, hablando de la luz
- **none**: ninguno
"#,
        concepts: &["be used to", "run out of", "realize"],
        order_index: 71,
        estimated_minutes: 5,
        questions: &[
            QuestionSeed {
                prompt: "How did the son feel when they arrived?",
                options: &["He was happy", "He was sleepy", "He was shocked"],
                correct_index: 2,
                explanation: "`As if I had sold his bed`: estaba horrorizado.",
            },
            QuestionSeed {
                prompt: "Why did they tell stories in the dark?",
                options: &[
                    "There was no electricity",
                    "They were tired of cards",
                    "It was a tradition",
                ],
                correct_index: 0,
                explanation: "`The lights went out` es «se fue la luz».",
            },
            QuestionSeed {
                prompt: "How big is the island?",
                options: &[
                    "It takes a day to cross it",
                    "The text doesn't say anything",
                    "You can walk around it in two hours",
                ],
                correct_index: 2,
                explanation: "`It took us only two hours`.",
            },
            QuestionSeed {
                prompt: "What did the narrator realize?",
                options: &[
                    "The boat was late",
                    "The messages weren't important",
                    "The phones were broken",
                ],
                correct_index: 1,
                explanation: "`None of them was important`.",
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
        order_index: 72,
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
        order_index: 73,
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
        order_index: 74,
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
        order_index: 75,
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
        order_index: 76,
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
        slug: "ingles-r-puente",
        title: "El puente que nadie quería",
        summary: "Un relato en voz pasiva y estilo indirecto.",
        content_md: r#"# El puente que nadie quería

The bridge was built in 1911, and at first everybody hated it. The newspapers claimed that it
was ugly, expensive and dangerous. A famous poet said that it had ruined the river. A letter
signed by two hundred citizens asked the mayor to pull it down.

The mayor replied that he would think about it. He thought about it for eleven years.

Meanwhile, something curious happened. Farmers who had never crossed the river began to sell
their vegetables on the other side. Children were sent to a better school. Couples were seen
walking there in the evening, and a few of them got married.

In 1944 the bridge was damaged by a flood. This time nobody suggested pulling it down. It was
repaired in six weeks by volunteers, who refused to be paid. Among them was the old poet,
carrying stones. When a journalist reminded him of his words, he said that he had been talking
about a different bridge.

## Palabras del texto

- **mayor**: alcalde
- **pull down**: derribar
- **meanwhile**: mientras tanto
- **flood**: inundación
- **refuse**: negarse a
"#,
        concepts: &["be built", "claim", "had never + participio"],
        order_index: 77,
        estimated_minutes: 5,
        questions: &[
            QuestionSeed {
                prompt: "What was the first reaction to the bridge?",
                options: &[
                    "People disliked it",
                    "People were proud of it",
                    "Nobody noticed it",
                ],
                correct_index: 0,
                explanation: "`At first everybody hated it`.",
            },
            QuestionSeed {
                prompt: "What did the mayor really do about the letter?",
                options: &[
                    "He pulled the bridge down",
                    "He repaired the bridge",
                    "Nothing",
                ],
                correct_index: 2,
                explanation: "«Lo pensó once años»: es una ironía.",
            },
            QuestionSeed {
                prompt: "How did the bridge change people's lives?",
                options: &[
                    "It made vegetables expensive",
                    "It connected them with work, school and each other",
                    "It caused the flood",
                ],
                correct_index: 1,
                explanation: "Agricultores, niños y parejas lo aprovecharon.",
            },
            QuestionSeed {
                prompt: "Why is the poet's answer funny?",
                options: &[
                    "He had built another one",
                    "It was obviously the same bridge",
                    "He didn't remember the river",
                ],
                correct_index: 1,
                explanation: "No quiere admitir que cambió de opinión.",
            },
        ],
    },
    LessonSeed {
        path_slug: CONCEPTS,
        slug: "ingles-r-decision",
        title: "Demasiadas opciones",
        summary: "Un ensayo breve sobre decidir.",
        content_md: r#"# Demasiadas opciones

Imagine a shop with thirty kinds of jam. It sounds wonderful, doesn't it? Yet many of us would
walk out with none, unable to decide.

We usually believe that more choice means more freedom. Up to a point, that is true. However,
every option we take is also a list of options we give up. The longer the list, the easier it
is to regret. If there had been only two jams, we would have bought one and forgotten about it.

So what can we do? One answer is to decide in advance what is good enough. Instead of asking
"Is this the best?", ask "Is this what I need?" The first question never ends, whereas the
second can be answered in a minute.

Some decisions deserve weeks of thought. Most of them are only jam.

## Palabras del texto

- **jam**: mermelada
- **yet**: sin embargo, al principio de la frase
- **up to a point**: hasta cierto punto
- **in advance**: de antemano
- **whereas**: mientras que
"#,
        concepts: &["the more ..., the more ...", "whether", "regret"],
        order_index: 78,
        estimated_minutes: 5,
        questions: &[
            QuestionSeed {
                prompt: "What is the main idea of the text?",
                options: &[
                    "Too many options can make deciding harder",
                    "Shops should sell more jam",
                    "Freedom is not important",
                ],
                correct_index: 0,
                explanation: "El segundo párrafo desarrolla esa idea.",
            },
            QuestionSeed {
                prompt: "What does \"Yet\" mean at the beginning of the sentence?",
                options: &["Todavía", "Ya", "Sin embargo"],
                correct_index: 2,
                explanation: "Al inicio de la frase introduce un contraste.",
            },
            QuestionSeed {
                prompt: "What does the author recommend?",
                options: &[
                    "Decide what is good enough",
                    "Always look for the best",
                    "Ask other people",
                ],
                correct_index: 0,
                explanation: "`Decide in advance what is good enough`.",
            },
            QuestionSeed {
                prompt: "What does \"Most of them are only jam\" suggest?",
                options: &[
                    "People buy too much jam",
                    "Food is a serious matter",
                    "Most decisions are not so important",
                ],
                correct_index: 2,
                explanation: "La mermelada representa lo que no merece tanta duda.",
            },
        ],
    },
    LessonSeed {
        path_slug: CONCEPTS,
        slug: "ingles-r-codigo",
        title: "El fallo de las tres de la madrugada",
        summary: "La historia de un error de programación.",
        content_md: r#"# El fallo de las tres de la madrugada

At 3:07 a.m. my phone rang.

"The payments are down," said a voice.

"Nobody can buy anything." I had deployed a small change that evening. It was only one line, so
I hadn't tested it.

We rolled back to the previous version, and the shop came back to life. It had been down for
nineteen minutes. I spent the rest of the night preparing my apology.

The next morning my manager asked everybody to sit down. I was expecting the worst.

"I'm not interested in who did it," she said.

"I want to know why it was possible." That question changed the meeting. We discovered that the
tests could be skipped, that the alerts arrived late and that the guide was out of date.

Of course, I should have tested that line. But if she had only blamed me, the same thing would
have happened to somebody else a month later. Now nobody can deploy without running the tests.
And I sleep much better.

## Palabras del texto

- **be down**: no funcionar, hablando de un servicio
- **deploy**: desplegar
- **apology**: disculpa
- **skip**: saltarse
- **out of date**: anticuado
"#,
        concepts: &["should have + participio", "blame", "roll back"],
        order_index: 79,
        estimated_minutes: 5,
        questions: &[
            QuestionSeed {
                prompt: "What caused the problem?",
                options: &[
                    "A phone call",
                    "A change that hadn't been tested",
                    "A slow network",
                ],
                correct_index: 1,
                explanation: "`I hadn't tested it`.",
            },
            QuestionSeed {
                prompt: "How did they solve it at night?",
                options: &[
                    "They wrote a new line",
                    "They went back to the previous version",
                    "They waited until morning",
                ],
                correct_index: 1,
                explanation: "Es lo que significa `roll back`.",
            },
            QuestionSeed {
                prompt: "What did the manager want to find out?",
                options: &[
                    "Why it could happen",
                    "Who was guilty",
                    "How much money they had lost",
                ],
                correct_index: 0,
                explanation: "`I want to know why it was possible`.",
            },
            QuestionSeed {
                prompt: "What would have happened if she had only blamed him?",
                options: &[
                    "He would have been promoted",
                    "The shop would have closed",
                    "Somebody else would have made the same mistake",
                ],
                correct_index: 2,
                explanation: "Es el tercer condicional del último párrafo.",
            },
        ],
    },
    LessonSeed {
        path_slug: CONCEPTS,
        slug: "ingles-r-faro",
        title: "La última farera",
        summary: "Un relato más largo, con descripciones y saltos en el tiempo.",
        content_md: r#"# La última farera

For thirty-four years, Ingrid had lit the lamp every evening. She would climb the hundred and
twelve steps slowly, talking to the wind as if it were an old neighbor. Then one day a letter
arrived. The lighthouse would be automatic from January. She was no longer needed.

The engineer who installed the computer was young and polite.

"You must be happy," he said. "No more stairs."

Ingrid smiled and offered him some tea.

In February there was a terrible storm. At midnight the electricity failed, and the computer
went dark. A fishing boat was coming home with five people on board. The captain later said
that he had been about to turn towards the rocks when he saw a light. It was small and yellow,
and it was moving.

They found her at the top, holding an oil lamp.

"How did you know we were there?" asked the captain.

"I didn't," said Ingrid. "I just couldn't sleep without saying good night to the sea."

## Palabras del texto

- **lighthouse**: faro
- **light, lit**: encender; `lit` es el pasado
- **step**: escalón, paso
- **on board**: a bordo
- **be about to**: estar a punto de
"#,
        concepts: &["no longer", "would", "as if"],
        order_index: 80,
        estimated_minutes: 5,
        questions: &[
            QuestionSeed {
                prompt: "Why did Ingrid lose her job?",
                options: &[
                    "The lighthouse became automatic",
                    "She was too slow",
                    "There were no more ships",
                ],
                correct_index: 0,
                explanation: "`The lighthouse would be automatic from January`.",
            },
            QuestionSeed {
                prompt: "What did the engineer think?",
                options: &[
                    "She should learn computers",
                    "The storm was coming",
                    "She would be glad to stop climbing",
                ],
                correct_index: 2,
                explanation: "«Se acabaron las escaleras»: creía que era una buena noticia.",
            },
            QuestionSeed {
                prompt: "Why was the light moving?",
                options: &[
                    "The lighthouse was falling",
                    "She was holding it in her hand",
                    "The boat was on fire",
                ],
                correct_index: 1,
                explanation: "Sostenía una lámpara de aceite.",
            },
            QuestionSeed {
                prompt: "Why did she go up that night?",
                options: &[
                    "She had seen the boat",
                    "Out of habit and love for the sea",
                    "The captain had called her",
                ],
                correct_index: 1,
                explanation: "`I didn't know`: fue solo a dar las buenas noches al mar.",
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
        order_index: 81,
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
                options: &["underscore", "dash", "slash"],
                correct_index: 0,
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
        order_index: 82,
        estimated_minutes: 5,
        questions: &[
            QuestionSeed {
                prompt: "¿Qué indica `should` en una guía?",
                options: &["Una obligación", "Una prohibición", "Una recomendación"],
                correct_index: 2,
                explanation: "Lo obligatorio va con `must`.",
            },
            QuestionSeed {
                prompt: "¿Qué significa `Otherwise, the build fails`?",
                options: &[
                    "Además, la compilación falla",
                    "De lo contrario, la compilación falla",
                    "Por eso la compilación falla",
                ],
                correct_index: 1,
                explanation: "`Otherwise` presenta qué pasa si no se cumple.",
            },
            QuestionSeed {
                prompt: "`Unable to open file`:",
                options: &[
                    "El archivo no se debe abrir",
                    "No se pudo abrir el archivo",
                    "El archivo está abierto",
                ],
                correct_index: 1,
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
        order_index: 83,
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
                    "Te responderé más tarde",
                    "Volveré contigo",
                    "Te devolveré el código",
                ],
                correct_index: 0,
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
        order_index: 84,
        estimated_minutes: 5,
        questions: &[
            QuestionSeed {
                prompt: "¿Cómo dices «Tengo una duda» sobre la tarea?",
                options: &["I have a doubt", "I am a doubt", "I have a question"],
                correct_index: 2,
                explanation: "`Doubt` expresa desconfianza, no una consulta.",
            },
            QuestionSeed {
                prompt: "¿Qué significa `I'm blocked`?",
                options: &[
                    "Estoy ocupado",
                    "No puedo avanzar por algo externo",
                    "He terminado",
                ],
                correct_index: 1,
                explanation: "Sirve para pedir ayuda al equipo.",
            },
            QuestionSeed {
                prompt: "¿Qué tiempo se usa para lo que hiciste ayer?",
                options: &["Presente perfecto", "Pasado simple", "Presente simple"],
                correct_index: 1,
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
        order_index: 85,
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
                options: &["Carrera universitaria", "Trayectoria laboral", "Puesto"],
                correct_index: 0,
                explanation: "La trayectoria es `career`.",
            },
        ],
    },
];
