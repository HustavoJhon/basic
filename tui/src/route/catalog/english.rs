//! Ruta de inglés. Cada lección incluye las frases que se practican escribiendo.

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
            .lab("ingles-sonidos")
            .phrases(&[
                (
                    "How do you spell your name?",
                    "¿Cómo se deletrea tu nombre?",
                ),
                (
                    "Can you repeat that, please?",
                    "¿Puedes repetir eso, por favor?",
                ),
                ("I don't know the answer.", "No sé la respuesta."),
                (
                    "She thinks about three things.",
                    "Ella piensa en tres cosas.",
                ),
                ("This is my mother.", "Esta es mi madre."),
                ("Listen to the teacher.", "Escucha al profesor."),
                ("Write your name here.", "Escribe tu nombre aquí."),
                ("The school is in Spain.", "La escuela está en España."),
                ("He has a very big house.", "Él tiene una casa muy grande."),
                ("What does this word mean?", "¿Qué significa esta palabra?"),
            ]),
            lesson(
                "saludos",
                "Saludos y presentaciones",
                "Saludar, presentarse, dar las gracias y despedirse.",
                &["Nice to meet you", "How are you?", "Good night"],
                &["ingles/saludos.md"],
            )
            .lab("ingles-saludos")
            .phrases(&[
                ("Hi! My name is Ana.", "¡Hola! Me llamo Ana."),
                ("What's your name?", "¿Cómo te llamas?"),
                ("Nice to meet you.", "Encantado de conocerte."),
                ("Where are you from?", "¿De dónde eres?"),
                ("I'm from Mexico.", "Soy de México."),
                ("How are you today?", "¿Cómo estás hoy?"),
                ("Fine, thanks. And you?", "Bien, gracias. ¿Y tú?"),
                ("You're welcome.", "De nada."),
                (
                    "Excuse me, where is the exit?",
                    "Disculpe, ¿dónde está la salida?",
                ),
                (
                    "See you tomorrow. Have a nice day!",
                    "Hasta mañana. ¡Que tengas un buen día!",
                ),
            ]),
            lesson(
                "pronombres",
                "Pronombres personales",
                "I, you, he, she, it, we y they: quién hace la acción.",
                &["sujeto obligatorio", "it", "you"],
                &["ingles/pronombres.md"],
            )
            .lab("ingles-pronombres")
            .phrases(&[
                ("I am a student.", "Soy estudiante."),
                ("You are my friend.", "Eres mi amigo."),
                ("He is my brother.", "Él es mi hermano."),
                ("She is a doctor.", "Ella es médica."),
                ("It is very cold today.", "Hoy hace mucho frío."),
                ("We are at home.", "Estamos en casa."),
                ("They are from Chile.", "Ellos son de Chile."),
                ("The car is new. It is red.", "El coche es nuevo. Es rojo."),
                (
                    "It is late and we are tired.",
                    "Es tarde y estamos cansados.",
                ),
                (
                    "My sister and I are happy.",
                    "Mi hermana y yo estamos felices.",
                ),
            ]),
            lesson(
                "to-be",
                "El verbo to be",
                "Ser y estar con un solo verbo: am, is y are.",
                &["to be", "contracción", "edad con to be"],
                &["ingles/to_be.md"],
            )
            .lab("ingles-to-be")
            .phrases(&[
                ("I'm twenty years old.", "Tengo veinte años."),
                ("She's a teacher.", "Ella es profesora."),
                ("We're from Spain.", "Somos de España."),
                ("They're at school.", "Están en la escuela."),
                ("I'm hungry and thirsty.", "Tengo hambre y sed."),
                ("You're right.", "Tienes razón."),
                ("The keys are on the table.", "Las llaves están en la mesa."),
                ("It's a beautiful day.", "Es un día precioso."),
                ("He's afraid of dogs.", "Él tiene miedo a los perros."),
                (
                    "My parents are very tired.",
                    "Mis padres están muy cansados.",
                ),
            ]),
            lesson(
                "to-be-preguntas",
                "Preguntas y negaciones con to be",
                "Cambiar el orden para preguntar y añadir not para negar.",
                &["inversión", "not", "respuesta corta"],
                &["ingles/to_be_preguntas.md"],
            )
            .lab("ingles-to-be-preguntas")
            .phrases(&[
                ("Are you ready?", "¿Estás listo?"),
                ("Yes, I am.", "Sí, lo estoy."),
                ("Is she at home?", "¿Está ella en casa?"),
                ("No, she isn't.", "No, no está."),
                ("I'm not tired.", "No estoy cansado."),
                ("Where are my keys?", "¿Dónde están mis llaves?"),
                ("They aren't from here.", "Ellos no son de aquí."),
                ("Is this your phone?", "¿Es este tu teléfono?"),
                ("Who is that man?", "¿Quién es ese hombre?"),
                ("Why are you sad?", "¿Por qué estás triste?"),
            ]),
            lesson(
                "articulos",
                "Artículos: a, an y the",
                "Cuándo se usa cada artículo y cuándo no se usa ninguno.",
                &["a / an", "the", "sin artículo"],
                &["ingles/articulos.md"],
            )
            .lab("ingles-articulos")
            .phrases(&[
                (
                    "I have a dog. The dog is black.",
                    "Tengo un perro. El perro es negro.",
                ),
                (
                    "She eats an apple every day.",
                    "Ella come una manzana cada día.",
                ),
                ("I like music.", "Me gusta la música."),
                ("Close the door, please.", "Cierra la puerta, por favor."),
                ("It takes an hour.", "Se tarda una hora."),
                ("He is an engineer.", "Él es ingeniero."),
                ("Life is short.", "La vida es corta."),
                ("The sun is very hot.", "El sol está muy caliente."),
                ("We have breakfast at eight.", "Desayunamos a las ocho."),
                ("Cats sleep a lot.", "Los gatos duermen mucho."),
            ]),
            lesson(
                "plurales",
                "El plural",
                "Añadir s, cambios de escritura y los plurales irregulares.",
                &["-s / -es", "-ies", "irregular"],
                &["ingles/plurales.md"],
            )
            .lab("ingles-plurales")
            .phrases(&[
                ("I have two brothers.", "Tengo dos hermanos."),
                ("The boxes are empty.", "Las cajas están vacías."),
                (
                    "The children are in the park.",
                    "Los niños están en el parque.",
                ),
                (
                    "These people are very kind.",
                    "Estas personas son muy amables.",
                ),
                ("My feet are cold.", "Tengo los pies fríos."),
                (
                    "Big cities are expensive.",
                    "Las ciudades grandes son caras.",
                ),
                ("Brush your teeth.", "Cepíllate los dientes."),
                ("The women are at work.", "Las mujeres están en el trabajo."),
                ("I need three red pens.", "Necesito tres bolígrafos rojos."),
                (
                    "There are five knives on the table.",
                    "Hay cinco cuchillos en la mesa.",
                ),
            ]),
            lesson(
                "numeros",
                "Números, horas y fechas",
                "Contar, decir la hora, los días y los meses.",
                &["-teen / -ty", "half past", "ordinal"],
                &["ingles/numeros.md"],
            )
            .lab("ingles-numeros")
            .phrases(&[
                ("It's half past seven.", "Son las siete y media."),
                (
                    "The meeting is at ten o'clock.",
                    "La reunión es a las diez.",
                ),
                ("It's quarter to nine.", "Son las nueve menos cuarto."),
                ("Today is Wednesday.", "Hoy es miércoles."),
                ("My birthday is in October.", "Mi cumpleaños es en octubre."),
                (
                    "There are thirty students in the class.",
                    "Hay treinta estudiantes en la clase.",
                ),
                (
                    "She is forty-two years old.",
                    "Ella tiene cuarenta y dos años.",
                ),
                ("What time is it?", "¿Qué hora es?"),
                ("It costs one hundred dollars.", "Cuesta cien dólares."),
                ("The first day is Monday.", "El primer día es el lunes."),
            ]),
            lesson(
                "demostrativos",
                "This, that, these, those",
                "Señalar lo que está cerca y lo que está lejos.",
                &["this / these", "that / those", "one / ones"],
                &["ingles/demostrativos.md"],
            )
            .lab("ingles-demostrativos")
            .phrases(&[
                ("This is my friend Leo.", "Este es mi amigo Leo."),
                ("These are my keys.", "Estas son mis llaves."),
                ("That car is very fast.", "Ese coche es muy rápido."),
                ("Those shoes are expensive.", "Esos zapatos son caros."),
                ("What is this?", "¿Qué es esto?"),
                ("That's a good idea.", "Esa es una buena idea."),
                ("I like this one.", "Me gusta este."),
                ("Are these books yours?", "¿Son tuyos estos libros?"),
                ("Who are those people?", "¿Quiénes son esas personas?"),
                ("I prefer the blue ones.", "Prefiero los azules."),
            ]),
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
            .lab("ingles-presente-simple")
            .phrases(&[
                ("I get up at seven.", "Me levanto a las siete."),
                ("She works in a hospital.", "Ella trabaja en un hospital."),
                ("We have lunch at one.", "Almorzamos a la una."),
                ("He goes to work by bus.", "Él va al trabajo en autobús."),
                ("They live near the beach.", "Viven cerca de la playa."),
                (
                    "My brother studies medicine.",
                    "Mi hermano estudia medicina.",
                ),
                ("The train leaves at nine.", "El tren sale a las nueve."),
                ("She has two children.", "Ella tiene dos hijos."),
                (
                    "I love coffee in the morning.",
                    "Me encanta el café por la mañana.",
                ),
                (
                    "He watches TV after dinner.",
                    "Él ve la tele después de cenar.",
                ),
            ]),
            lesson(
                "do-does",
                "Preguntas y negaciones con do y does",
                "El auxiliar que hace falta para preguntar y negar.",
                &["auxiliar", "don't / doesn't", "verbo base"],
                &["ingles/do_does.md"],
            )
            .lab("ingles-do-does")
            .phrases(&[
                ("Do you speak English?", "¿Hablas inglés?"),
                ("I don't understand.", "No entiendo."),
                ("Does she live here?", "¿Vive ella aquí?"),
                ("He doesn't eat meat.", "Él no come carne."),
                ("Do they have children?", "¿Tienen hijos?"),
                ("We don't work on Sundays.", "No trabajamos los domingos."),
                ("Does it work?", "¿Funciona?"),
                ("No, it doesn't.", "No, no funciona."),
                ("I don't have time today.", "Hoy no tengo tiempo."),
                ("Do you like this song?", "¿Te gusta esta canción?"),
            ]),
            lesson(
                "preguntas-wh",
                "Preguntas con what, where, when...",
                "Pedir información con palabras interrogativas.",
                &["wh-", "orden", "how + adjetivo"],
                &["ingles/preguntas_wh.md"],
            )
            .lab("ingles-preguntas-wh")
            .phrases(&[
                ("Where do you live?", "¿Dónde vives?"),
                ("What do you do?", "¿A qué te dedicas?"),
                ("When does the class start?", "¿Cuándo empieza la clase?"),
                ("Why are you late?", "¿Por qué llegas tarde?"),
                ("Because I missed the bus.", "Porque perdí el autobús."),
                ("How much is this shirt?", "¿Cuánto cuesta esta camisa?"),
                ("Who lives in that house?", "¿Quién vive en esa casa?"),
                ("How long does it take?", "¿Cuánto se tarda?"),
                ("Which color do you prefer?", "¿Qué color prefieres?"),
                (
                    "How often do you exercise?",
                    "¿Con qué frecuencia haces ejercicio?",
                ),
            ]),
            lesson(
                "posesivos",
                "Posesivos: my, mine y 's",
                "De quién es algo.",
                &["my, your, his...", "'s", "mine, yours..."],
                &["ingles/posesivos.md"],
            )
            .lab("ingles-posesivos")
            .phrases(&[
                (
                    "This is my sister's room.",
                    "Esta es la habitación de mi hermana.",
                ),
                ("Is this bag yours?", "¿Es tuyo este bolso?"),
                ("No, it isn't mine.", "No, no es mío."),
                ("Her name is Julia.", "Ella se llama Julia."),
                ("His car is very old.", "El coche de él es muy viejo."),
                (
                    "Our house is near the river.",
                    "Nuestra casa está cerca del río.",
                ),
                (
                    "Their children go to school.",
                    "Los hijos de ellos van a la escuela.",
                ),
                ("The dog is in its bed.", "El perro está en su cama."),
                (
                    "We are at my parents' house.",
                    "Estamos en casa de mis padres.",
                ),
                ("Whose phone is this?", "¿De quién es este teléfono?"),
            ]),
            lesson(
                "adjetivos",
                "Adjetivos y descripciones",
                "Describir personas y cosas: posición, orden e intensidad.",
                &["posición", "very / really", "-ed / -ing"],
                &["ingles/adjetivos.md"],
            )
            .lab("ingles-adjetivos")
            .phrases(&[
                (
                    "She has long brown hair.",
                    "Ella tiene el pelo largo y castaño.",
                ),
                ("It's a big old house.", "Es una casa grande y vieja."),
                ("The film is boring.", "La película es aburrida."),
                ("I'm bored.", "Estoy aburrido."),
                (
                    "This coffee is too hot.",
                    "Este café está demasiado caliente.",
                ),
                ("He is tall and friendly.", "Él es alto y simpático."),
                ("What is she like?", "¿Cómo es ella?"),
                (
                    "She is quiet but very funny.",
                    "Es callada, pero muy divertida.",
                ),
                ("I'm interested in history.", "Me interesa la historia."),
                (
                    "The new teacher is really good.",
                    "El nuevo profesor es muy bueno.",
                ),
            ]),
            lesson(
                "there-is",
                "There is y there are",
                "Decir que hay algo, preguntar si lo hay y negarlo.",
                &["there is", "there are", "any"],
                &["ingles/there_is.md"],
            )
            .lab("ingles-there-is")
            .phrases(&[
                ("There is a bank near here.", "Hay un banco cerca de aquí."),
                ("There are two bedrooms.", "Hay dos dormitorios."),
                ("Is there a bathroom?", "¿Hay un baño?"),
                ("There isn't a lift.", "No hay ascensor."),
                ("Are there any questions?", "¿Hay alguna pregunta?"),
                ("There aren't any eggs.", "No hay huevos."),
                ("There are many people here.", "Hay mucha gente aquí."),
                (
                    "There's a problem with my computer.",
                    "Hay un problema con mi ordenador.",
                ),
                ("How many chairs are there?", "¿Cuántas sillas hay?"),
                ("There is milk in the fridge.", "Hay leche en la nevera."),
            ]),
            lesson(
                "lugar",
                "Preposiciones de lugar",
                "In, on, at y cómo decir dónde está algo.",
                &["in", "on", "at"],
                &["ingles/lugar.md"],
            )
            .lab("ingles-lugar")
            .phrases(&[
                ("The book is on the table.", "El libro está en la mesa."),
                (
                    "The cat is under the bed.",
                    "El gato está debajo de la cama.",
                ),
                ("I'm at the bus stop.", "Estoy en la parada de autobús."),
                (
                    "She lives in a small town.",
                    "Ella vive en un pueblo pequeño.",
                ),
                (
                    "The bank is next to the hotel.",
                    "El banco está al lado del hotel.",
                ),
                (
                    "Turn left at the corner.",
                    "Gira a la izquierda en la esquina.",
                ),
                ("Go straight ahead.", "Siga todo recto."),
                (
                    "The park is behind the school.",
                    "El parque está detrás de la escuela.",
                ),
                ("How do I get to the station?", "¿Cómo llego a la estación?"),
                (
                    "It's between the bank and the cafe.",
                    "Está entre el banco y la cafetería.",
                ),
            ]),
            lesson(
                "tiempo",
                "Preposiciones de tiempo",
                "In, on y at para decir cuándo.",
                &["at", "on", "in"],
                &["ingles/tiempo.md"],
            )
            .lab("ingles-tiempo")
            .phrases(&[
                ("The shop opens at nine.", "La tienda abre a las nueve."),
                (
                    "I play football on Saturdays.",
                    "Juego al fútbol los sábados.",
                ),
                ("It's cold in winter.", "Hace frío en invierno."),
                ("She was born in 1998.", "Ella nació en 1998."),
                ("We work from nine to five.", "Trabajamos de nueve a cinco."),
                ("I study in the evening.", "Estudio por la tarde."),
                ("I can't sleep at night.", "No puedo dormir por la noche."),
                ("See you next week.", "Nos vemos la semana que viene."),
                (
                    "Finish the report by Friday.",
                    "Termina el informe para el viernes.",
                ),
                (
                    "The exam is in two days.",
                    "El examen es dentro de dos días.",
                ),
            ]),
            lesson(
                "frecuencia",
                "Adverbios de frecuencia",
                "Always, usually, sometimes, never y dónde se colocan.",
                &["posición", "never", "once / twice"],
                &["ingles/frecuencia.md"],
            )
            .lab("ingles-frecuencia")
            .phrases(&[
                (
                    "I always drink tea in the morning.",
                    "Siempre bebo té por la mañana.",
                ),
                ("He is never late.", "Él nunca llega tarde."),
                ("We usually eat at home.", "Normalmente comemos en casa."),
                (
                    "She often works at night.",
                    "Ella a menudo trabaja de noche.",
                ),
                (
                    "Sometimes I walk to work.",
                    "A veces voy andando al trabajo.",
                ),
                (
                    "I go to the gym twice a week.",
                    "Voy al gimnasio dos veces por semana.",
                ),
                ("They rarely watch TV.", "Ellos rara vez ven la tele."),
                ("I never eat meat.", "Nunca como carne."),
                ("How often do you travel?", "¿Con qué frecuencia viajas?"),
                (
                    "I call my mother every day.",
                    "Llamo a mi madre todos los días.",
                ),
            ]),
            lesson(
                "can",
                "Can y can't",
                "Habilidad, permiso y peticiones.",
                &["verbo modal", "can", "could"],
                &["ingles/can.md"],
            )
            .lab("ingles-can")
            .phrases(&[
                ("Can you help me?", "¿Puedes ayudarme?"),
                ("I can't find my phone.", "No encuentro mi teléfono."),
                (
                    "She can speak three languages.",
                    "Ella sabe hablar tres idiomas.",
                ),
                ("Can I sit here?", "¿Puedo sentarme aquí?"),
                (
                    "Could you repeat that, please?",
                    "¿Podría repetir eso, por favor?",
                ),
                ("He can play the guitar.", "Él sabe tocar la guitarra."),
                ("You can pay by card.", "Puedes pagar con tarjeta."),
                ("I can't hear you.", "No te oigo."),
                ("Can we start now?", "¿Podemos empezar ya?"),
                ("We can meet at six.", "Podemos vernos a las seis."),
            ]),
            lesson(
                "imperativo",
                "Órdenes, consejos y propuestas",
                "El imperativo, don't y let's.",
                &["imperativo", "don't", "let's"],
                &["ingles/imperativo.md"],
            )
            .lab("ingles-imperativo")
            .phrases(&[
                ("Open the window, please.", "Abre la ventana, por favor."),
                ("Don't worry.", "No te preocupes."),
                ("Be careful!", "¡Ten cuidado!"),
                ("Let's go to the cinema.", "Vamos al cine."),
                ("Don't be late.", "No llegues tarde."),
                ("Turn off the lights.", "Apaga las luces."),
                ("Would you like some water?", "¿Quieres un poco de agua?"),
                ("I'd like a coffee, please.", "Quisiera un café, por favor."),
                ("Wait here for a moment.", "Espera aquí un momento."),
                (
                    "How about a pizza tonight?",
                    "¿Qué tal una pizza esta noche?",
                ),
            ]),
            lesson(
                "cantidades",
                "Cantidades: some, any, much, many",
                "Lo que se cuenta y lo que no se cuenta.",
                &["contable", "incontable", "a lot of"],
                &["ingles/cantidades.md"],
            )
            .lab("ingles-cantidades")
            .phrases(&[
                ("I have some milk.", "Tengo un poco de leche."),
                ("We don't have any bread.", "No tenemos pan."),
                ("How many eggs do you need?", "¿Cuántos huevos necesitas?"),
                ("How much money do you have?", "¿Cuánto dinero tienes?"),
                ("There is a lot of traffic today.", "Hoy hay mucho tráfico."),
                ("I need some information.", "Necesito información."),
                (
                    "She has a few friends here.",
                    "Ella tiene algunos amigos aquí.",
                ),
                ("Too many people came.", "Vino demasiada gente."),
                ("I drink too much coffee.", "Bebo demasiado café."),
                (
                    "We don't have enough time.",
                    "No tenemos suficiente tiempo.",
                ),
            ]),
            lesson(
                "objeto",
                "Pronombres de objeto",
                "Me, him, her, them: quién recibe la acción.",
                &["objeto", "dos objetos", "each other"],
                &["ingles/objeto.md"],
            )
            .lab("ingles-objeto")
            .phrases(&[
                ("I love you.", "Te quiero."),
                ("Call me tomorrow.", "Llámame mañana."),
                ("I don't know him.", "No lo conozco."),
                ("She helps us every day.", "Ella nos ayuda todos los días."),
                ("Give me the keys, please.", "Dame las llaves, por favor."),
                ("Can you tell me the time?", "¿Puedes decirme la hora?"),
                ("I see them on Fridays.", "Los veo los viernes."),
                ("This present is for her.", "Este regalo es para ella."),
                ("Come with me.", "Ven conmigo."),
                ("Send it to him today.", "Envíaselo hoy."),
            ]),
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
            .lab("ingles-presente-continuo")
            .phrases(&[
                ("I'm working right now.", "Estoy trabajando ahora mismo."),
                ("She is reading a book.", "Ella está leyendo un libro."),
                ("It's raining.", "Está lloviendo."),
                ("What are you doing?", "¿Qué estás haciendo?"),
                ("They aren't listening.", "No están escuchando."),
                ("He is making dinner.", "Él está haciendo la cena."),
                (
                    "Are you waiting for the bus?",
                    "¿Estás esperando el autobús?",
                ),
                (
                    "The children are running in the park.",
                    "Los niños están corriendo en el parque.",
                ),
                (
                    "We're meeting Ana on Friday.",
                    "Hemos quedado con Ana el viernes.",
                ),
                (
                    "I'm learning English this year.",
                    "Estoy aprendiendo inglés este año.",
                ),
            ]),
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
            .lab("ingles-simple-continuo")
            .phrases(&[
                ("I agree with you.", "Estoy de acuerdo contigo."),
                ("What do you do for a living?", "¿A qué te dedicas?"),
                (
                    "I usually drive, but today I'm walking.",
                    "Suelo conducir, pero hoy voy andando.",
                ),
                ("She wants a new job.", "Ella quiere un trabajo nuevo."),
                (
                    "I'm thinking about the problem.",
                    "Estoy pensando en el problema.",
                ),
                ("I think it's a good idea.", "Creo que es una buena idea."),
                (
                    "He's having lunch at the moment.",
                    "Está almorzando en este momento.",
                ),
                ("Do you understand the question?", "¿Entiendes la pregunta?"),
                ("We need more time.", "Necesitamos más tiempo."),
                (
                    "They are staying in a hotel this week.",
                    "Esta semana se alojan en un hotel.",
                ),
            ]),
            lesson(
                "pasado-be",
                "Was y were",
                "El pasado de to be: era, estaba, fui, estuve.",
                &["was", "were", "ago"],
                &["ingles/pasado_be.md"],
            )
            .lab("ingles-pasado-be")
            .phrases(&[
                ("I was at home last night.", "Anoche estuve en casa."),
                ("Were you busy yesterday?", "¿Estabas ocupado ayer?"),
                (
                    "The film wasn't very good.",
                    "La película no era muy buena.",
                ),
                (
                    "They were tired after the trip.",
                    "Estaban cansados después del viaje.",
                ),
                ("I was born in Lima.", "Nací en Lima."),
                (
                    "She was here five minutes ago.",
                    "Ella estaba aquí hace cinco minutos.",
                ),
                (
                    "There were many people at the party.",
                    "Había mucha gente en la fiesta.",
                ),
                ("How was your weekend?", "¿Qué tal tu fin de semana?"),
                ("It was great, thanks.", "Estupendo, gracias."),
                ("We weren't ready.", "No estábamos listos."),
            ]),
            lesson(
                "pasado-simple",
                "Pasado simple: verbos regulares",
                "Acciones terminadas: -ed, did y didn't.",
                &["-ed", "did", "acción terminada"],
                &["ingles/pasado_simple.md"],
            )
            .lab("ingles-pasado-simple")
            .phrases(&[
                (
                    "I worked until late yesterday.",
                    "Ayer trabajé hasta tarde.",
                ),
                ("Did you call your mother?", "¿Llamaste a tu madre?"),
                (
                    "She didn't answer the phone.",
                    "Ella no contestó al teléfono.",
                ),
                (
                    "We visited our friends last weekend.",
                    "Visitamos a nuestros amigos el fin de semana.",
                ),
                (
                    "He studied law at university.",
                    "Él estudió Derecho en la universidad.",
                ),
                (
                    "The rain stopped an hour ago.",
                    "La lluvia paró hace una hora.",
                ),
                (
                    "They lived in Paris for two years.",
                    "Vivieron en París dos años.",
                ),
                ("I didn't like the food.", "No me gustó la comida."),
                ("Where did you park the car?", "¿Dónde aparcaste el coche?"),
                (
                    "First we cooked, then we watched a film.",
                    "Primero cocinamos y luego vimos una película.",
                ),
            ]),
            lesson(
                "irregulares",
                "Pasado simple: verbos irregulares",
                "Los pasados que hay que aprender: went, had, saw.",
                &["irregular", "went", "familias"],
                &["ingles/irregulares.md"],
            )
            .lab("ingles-irregulares")
            .phrases(&[
                (
                    "I went to the beach on Sunday.",
                    "Fui a la playa el domingo.",
                ),
                ("She bought a new laptop.", "Ella compró un portátil nuevo."),
                ("We had a great time.", "Lo pasamos genial."),
                ("I saw your brother yesterday.", "Ayer vi a tu hermano."),
                ("He told me the truth.", "Él me dijo la verdad."),
                ("They came home late.", "Llegaron tarde a casa."),
                ("I thought it was Monday.", "Pensé que era lunes."),
                ("She wrote a long letter.", "Ella escribió una carta larga."),
                ("I didn't sleep well last night.", "Anoche no dormí bien."),
                ("Did you find your wallet?", "¿Encontraste tu cartera?"),
            ]),
            lesson(
                "pasado-continuo",
                "Pasado continuo",
                "Lo que estaba pasando cuando ocurrió otra cosa.",
                &["was / were + -ing", "while", "when"],
                &["ingles/pasado_continuo.md"],
            )
            .lab("ingles-pasado-continuo")
            .phrases(&[
                (
                    "I was sleeping when you called.",
                    "Estaba durmiendo cuando llamaste.",
                ),
                (
                    "What were you doing at nine?",
                    "¿Qué estabas haciendo a las nueve?",
                ),
                ("It was raining all day.", "Estuvo lloviendo todo el día."),
                (
                    "While I was cooking, he set the table.",
                    "Mientras yo cocinaba, él puso la mesa.",
                ),
                (
                    "They weren't paying attention.",
                    "No estaban prestando atención.",
                ),
                (
                    "She was driving to work when she saw it.",
                    "Iba en coche al trabajo cuando lo vio.",
                ),
                ("We were talking about you.", "Estábamos hablando de ti."),
                (
                    "He was wearing a black jacket.",
                    "Él llevaba una chaqueta negra.",
                ),
                ("Were you waiting for me?", "¿Me estabas esperando?"),
                (
                    "The lights went out while we were eating.",
                    "Se fue la luz mientras comíamos.",
                ),
            ]),
            lesson(
                "futuro",
                "El futuro: will y going to",
                "Decidir, planear y predecir.",
                &["will", "going to", "won't"],
                &["ingles/futuro.md"],
            )
            .lab("ingles-futuro")
            .phrases(&[
                (
                    "I'll help you with your bags.",
                    "Te ayudaré con las bolsas.",
                ),
                ("We're going to buy a house.", "Vamos a comprar una casa."),
                ("It's going to rain.", "Va a llover."),
                ("I won't tell anyone.", "No se lo diré a nadie."),
                ("What are you going to do?", "¿Qué vas a hacer?"),
                (
                    "I'll call you when I get home.",
                    "Te llamaré cuando llegue a casa.",
                ),
                (
                    "She will probably be late.",
                    "Ella probablemente llegará tarde.",
                ),
                (
                    "I'm going to start a new job.",
                    "Voy a empezar un trabajo nuevo.",
                ),
                ("Will you be there?", "¿Estarás allí?"),
                ("Everything will be fine.", "Todo irá bien."),
            ]),
            lesson(
                "comparativos",
                "Comparativos",
                "Más que, menos que y tan como.",
                &["-er than", "more ... than", "as ... as"],
                &["ingles/comparativos.md"],
            )
            .lab("ingles-comparativos")
            .phrases(&[
                (
                    "My brother is taller than me.",
                    "Mi hermano es más alto que yo.",
                ),
                (
                    "This phone is more expensive.",
                    "Este teléfono es más caro.",
                ),
                ("Today is better than yesterday.", "Hoy es mejor que ayer."),
                (
                    "She is as smart as her sister.",
                    "Ella es tan lista como su hermana.",
                ),
                (
                    "The traffic is worse in the morning.",
                    "El tráfico es peor por la mañana.",
                ),
                (
                    "It isn't as easy as it looks.",
                    "No es tan fácil como parece.",
                ),
                ("I feel much better today.", "Hoy me siento mucho mejor."),
                (
                    "Trains are faster than buses.",
                    "Los trenes son más rápidos que los autobuses.",
                ),
                (
                    "The city is bigger than I remember.",
                    "La ciudad es más grande de lo que recuerdo.",
                ),
                ("The sooner, the better.", "Cuanto antes, mejor."),
            ]),
            lesson(
                "superlativos",
                "Superlativos",
                "El más, el mejor y el peor.",
                &["the -est", "the most", "in / of"],
                &["ingles/superlativos.md"],
            )
            .lab("ingles-superlativos")
            .phrases(&[
                (
                    "She is the best player in the team.",
                    "Ella es la mejor jugadora del equipo.",
                ),
                (
                    "It was the worst day of my life.",
                    "Fue el peor día de mi vida.",
                ),
                (
                    "This is the oldest house in the town.",
                    "Esta es la casa más antigua del pueblo.",
                ),
                (
                    "He is the funniest person I know.",
                    "Es la persona más divertida que conozco.",
                ),
                (
                    "What is the most difficult part?",
                    "¿Cuál es la parte más difícil?",
                ),
                (
                    "It's one of the most famous songs.",
                    "Es una de las canciones más famosas.",
                ),
                (
                    "February is the shortest month.",
                    "Febrero es el mes más corto.",
                ),
                (
                    "Where is the nearest pharmacy?",
                    "¿Dónde está la farmacia más cercana?",
                ),
                (
                    "I bought the cheapest ticket.",
                    "Compré el billete más barato.",
                ),
                (
                    "Which is the fastest way?",
                    "¿Cuál es el camino más rápido?",
                ),
            ]),
            lesson(
                "obligacion",
                "Must, have to y should",
                "Obligaciones, prohibiciones y consejos.",
                &["have to", "mustn't", "should"],
                &["ingles/obligacion.md"],
            )
            .lab("ingles-obligacion")
            .phrases(&[
                ("You should see a doctor.", "Deberías ir al médico."),
                ("I have to get up early.", "Tengo que levantarme temprano."),
                ("You mustn't park here.", "No se puede aparcar aquí."),
                ("You don't have to pay.", "No tienes que pagar."),
                (
                    "She has to work on Saturday.",
                    "Ella tiene que trabajar el sábado.",
                ),
                ("What should I do?", "¿Qué debería hacer?"),
                (
                    "We had to wait for two hours.",
                    "Tuvimos que esperar dos horas.",
                ),
                ("Do I have to wear a tie?", "¿Tengo que llevar corbata?"),
                (
                    "You shouldn't drive so fast.",
                    "No deberías conducir tan rápido.",
                ),
                (
                    "You must be tired after the trip.",
                    "Debes de estar cansado después del viaje.",
                ),
            ]),
            lesson(
                "gerundio-infinitivo",
                "¿To do o doing?",
                "Qué forma lleva el segundo verbo.",
                &["-ing", "to + verbo", "verbo como sujeto"],
                &["ingles/gerundio_infinitivo.md"],
            )
            .lab("ingles-gerundio-infinitivo")
            .phrases(&[
                ("I want to learn English.", "Quiero aprender inglés."),
                (
                    "She enjoys reading at night.",
                    "A ella le gusta leer por la noche.",
                ),
                ("Thank you for helping me.", "Gracias por ayudarme."),
                (
                    "We decided to stay at home.",
                    "Decidimos quedarnos en casa.",
                ),
                ("He is good at drawing.", "Él dibuja bien."),
                (
                    "I finished writing the report.",
                    "Terminé de escribir el informe.",
                ),
                ("I want you to come with me.", "Quiero que vengas conmigo."),
                ("I came here to see you.", "Vine aquí para verte."),
                (
                    "Swimming is good for your health.",
                    "Nadar es bueno para la salud.",
                ),
                ("My father stopped smoking.", "Mi padre dejó de fumar."),
            ]),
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
            .lab("ingles-presente-perfecto")
            .phrases(&[
                (
                    "Have you ever been to London?",
                    "¿Has estado alguna vez en Londres?",
                ),
                ("I have never seen snow.", "Nunca he visto la nieve."),
                ("I've lost my keys.", "He perdido las llaves."),
                ("She has just arrived.", "Ella acaba de llegar."),
                ("Have you finished yet?", "¿Has terminado ya?"),
                ("We have already eaten.", "Ya hemos comido."),
                ("He hasn't called me yet.", "Todavía no me ha llamado."),
                (
                    "I've read that book twice.",
                    "He leído ese libro dos veces.",
                ),
                ("They have gone home.", "Se han ido a casa."),
                (
                    "It's the best film I've ever seen.",
                    "Es la mejor película que he visto.",
                ),
            ]),
            lesson(
                "perfecto-o-pasado",
                "¿Perfecto o pasado?",
                "Elegir entre I have done y I did.",
                &["momento terminado", "tiempo abierto", "detalles"],
                &["ingles/perfecto_o_pasado.md"],
            )
            .lab("ingles-perfecto-o-pasado")
            .phrases(&[
                ("I saw him last night.", "Lo vi anoche."),
                ("I have seen that film.", "He visto esa película."),
                ("When did you arrive?", "¿Cuándo llegaste?"),
                (
                    "Have you ever eaten sushi?",
                    "¿Has comido sushi alguna vez?",
                ),
                ("Yes, I tried it last year.", "Sí, lo probé el año pasado."),
                (
                    "She has written five books so far.",
                    "Ella ha escrito cinco libros hasta ahora.",
                ),
                (
                    "She wrote her first book in 2010.",
                    "Escribió su primer libro en 2010.",
                ),
                (
                    "I've had two meetings today.",
                    "Hoy he tenido dos reuniones.",
                ),
                (
                    "We moved here three years ago.",
                    "Nos mudamos aquí hace tres años.",
                ),
                ("He has broken his arm.", "Se ha roto el brazo."),
            ]),
            lesson(
                "for-since",
                "For, since y how long",
                "Lo que empezó en el pasado y sigue.",
                &["for", "since", "perfecto continuo"],
                &["ingles/for_since.md"],
            )
            .lab("ingles-for-since")
            .phrases(&[
                (
                    "I have lived here for ten years.",
                    "Vivo aquí desde hace diez años.",
                ),
                (
                    "She has worked here since 2018.",
                    "Ella trabaja aquí desde 2018.",
                ),
                (
                    "How long have you been here?",
                    "¿Cuánto tiempo llevas aquí?",
                ),
                (
                    "I've been waiting for an hour.",
                    "Llevo una hora esperando.",
                ),
                (
                    "We've known each other since school.",
                    "Nos conocemos desde la escuela.",
                ),
                (
                    "It has been raining since Monday.",
                    "Lleva lloviendo desde el lunes.",
                ),
                (
                    "He's been studying all day.",
                    "Lleva todo el día estudiando.",
                ),
                (
                    "I haven't seen her for months.",
                    "No la veo desde hace meses.",
                ),
                (
                    "They have been married for two years.",
                    "Llevan dos años casados.",
                ),
                (
                    "How long have you been learning English?",
                    "¿Cuánto tiempo llevas aprendiendo inglés?",
                ),
            ]),
            lesson(
                "condicional-1",
                "Condicionales reales",
                "Si pasa esto, pasará aquello.",
                &["condicional cero", "primer condicional", "unless"],
                &["ingles/condicional_1.md"],
            )
            .lab("ingles-condicional-1")
            .phrases(&[
                (
                    "If it rains, we'll stay at home.",
                    "Si llueve, nos quedaremos en casa.",
                ),
                (
                    "I'll help you if I have time.",
                    "Te ayudaré si tengo tiempo.",
                ),
                (
                    "If you heat ice, it melts.",
                    "Si calientas el hielo, se derrite.",
                ),
                (
                    "If you see Ana, tell her to call me.",
                    "Si ves a Ana, dile que me llame.",
                ),
                (
                    "We'll be late unless we hurry.",
                    "Llegaremos tarde a menos que nos demos prisa.",
                ),
                (
                    "What will you do if you lose your job?",
                    "¿Qué harás si pierdes el trabajo?",
                ),
                (
                    "If you don't eat, you'll be hungry later.",
                    "Si no comes, luego tendrás hambre.",
                ),
                (
                    "Take an umbrella in case it rains.",
                    "Llévate un paraguas por si llueve.",
                ),
                ("You can stay if you want.", "Puedes quedarte si quieres."),
                (
                    "If she calls, I won't answer.",
                    "Si ella llama, no contestaré.",
                ),
            ]),
            lesson(
                "condicional-2",
                "Condicionales imaginarios",
                "Si tuviera, haría: el segundo condicional.",
                &["if + pasado", "would", "if I were you"],
                &["ingles/condicional_2.md"],
            )
            .lab("ingles-condicional-2")
            .phrases(&[
                (
                    "If I had more money, I would travel.",
                    "Si tuviera más dinero, viajaría.",
                ),
                ("What would you do in my place?", "¿Qué harías en mi lugar?"),
                ("If I were you, I would accept.", "Yo que tú, aceptaría."),
                ("I wish I had more time.", "Ojalá tuviera más tiempo."),
                (
                    "If she knew, she would tell us.",
                    "Si lo supiera, nos lo diría.",
                ),
                ("I wouldn't do that.", "Yo no haría eso."),
                (
                    "If we lived closer, we could walk.",
                    "Si viviéramos más cerca, podríamos ir andando.",
                ),
                (
                    "Would you live in another country?",
                    "¿Vivirías en otro país?",
                ),
                (
                    "He would help you if you asked him.",
                    "Él te ayudaría si se lo pidieras.",
                ),
                (
                    "It would be easier with your help.",
                    "Sería más fácil con tu ayuda.",
                ),
            ]),
            lesson(
                "phrasal-verbs",
                "Phrasal verbs",
                "Verbos que cambian de significado con una partícula.",
                &["phrasal verb", "separable", "pronombre en medio"],
                &["ingles/phrasal_verbs.md"],
            )
            .lab("ingles-phrasal-verbs")
            .phrases(&[
                ("I'm looking for my glasses.", "Estoy buscando mis gafas."),
                ("Turn it off, please.", "Apágalo, por favor."),
                ("Don't give up!", "¡No te rindas!"),
                (
                    "She looks after her grandmother.",
                    "Ella cuida de su abuela.",
                ),
                ("I'll pick you up at eight.", "Te recogeré a las ocho."),
                ("We ran out of milk.", "Nos quedamos sin leche."),
                ("Take off your shoes.", "Quítate los zapatos."),
                (
                    "The car broke down on the way.",
                    "El coche se averió por el camino.",
                ),
                (
                    "I need to find out the truth.",
                    "Necesito averiguar la verdad.",
                ),
                ("When are you coming back?", "¿Cuándo vuelves?"),
            ]),
            lesson(
                "conectores",
                "Conectores",
                "Unir ideas: because, so, although, however.",
                &["however", "although", "so"],
                &["ingles/conectores.md"],
            )
            .lab("ingles-conectores")
            .phrases(&[
                (
                    "I was tired, so I went home.",
                    "Estaba cansado, así que me fui a casa.",
                ),
                (
                    "Although it was late, we went out.",
                    "Aunque era tarde, salimos.",
                ),
                (
                    "I like the city. However, it's noisy.",
                    "Me gusta la ciudad. Sin embargo, es ruidosa.",
                ),
                (
                    "We stayed because of the weather.",
                    "Nos quedamos por el tiempo.",
                ),
                (
                    "Despite the rain, we had fun.",
                    "A pesar de la lluvia, nos divertimos.",
                ),
                (
                    "She speaks French, and also German.",
                    "Ella habla francés, y también alemán.",
                ),
                (
                    "I like fruit, such as apples.",
                    "Me gusta la fruta, como las manzanas.",
                ),
                ("That's why I called you.", "Por eso te llamé."),
                ("I don't like it either.", "A mí tampoco me gusta."),
                (
                    "Speak slowly so that I can understand.",
                    "Habla despacio para que pueda entender.",
                ),
            ]),
            lesson(
                "relativos",
                "Oraciones con who, which y that",
                "Dar más información sobre alguien o algo.",
                &["who", "which", "that"],
                &["ingles/relativos.md"],
            )
            .lab("ingles-relativos")
            .phrases(&[
                (
                    "I have a friend who lives in Rome.",
                    "Tengo un amigo que vive en Roma.",
                ),
                (
                    "The book I bought is great.",
                    "El libro que compré es genial.",
                ),
                (
                    "This is the house where I was born.",
                    "Esta es la casa donde nací.",
                ),
                (
                    "The man who called is my uncle.",
                    "El hombre que llamó es mi tío.",
                ),
                (
                    "I need a phone that works.",
                    "Necesito un teléfono que funcione.",
                ),
                ("What you say is true.", "Lo que dices es verdad."),
                (
                    "She is the person I work with.",
                    "Es la persona con la que trabajo.",
                ),
                (
                    "I met a girl whose father is a pilot.",
                    "Conocí a una chica cuyo padre es piloto.",
                ),
                (
                    "That's the day when we met.",
                    "Ese es el día en que nos conocimos.",
                ),
                (
                    "Is this the key that opens the door?",
                    "¿Es esta la llave que abre la puerta?",
                ),
            ]),
            lesson(
                "used-to",
                "Used to y be used to",
                "Lo que solías hacer y a lo que estás acostumbrado.",
                &["used to", "be used to", "get used to"],
                &["ingles/used_to.md"],
            )
            .lab("ingles-used-to")
            .phrases(&[
                ("I used to live near the sea.", "Antes vivía cerca del mar."),
                ("She used to play the piano.", "Ella solía tocar el piano."),
                ("I'm used to the noise.", "Estoy acostumbrado al ruido."),
                ("You'll get used to it.", "Te acostumbrarás."),
                (
                    "Did you use to have long hair?",
                    "¿Antes tenías el pelo largo?",
                ),
                (
                    "He is used to working at night.",
                    "Está acostumbrado a trabajar de noche.",
                ),
                (
                    "There used to be a cinema here.",
                    "Antes había un cine aquí.",
                ),
                (
                    "We didn't use to travel much.",
                    "Antes no viajábamos mucho.",
                ),
                (
                    "I'm getting used to the new job.",
                    "Me estoy acostumbrando al nuevo trabajo.",
                ),
                ("I usually get up at six.", "Suelo levantarme a las seis."),
            ]),
            lesson(
                "posibilidad",
                "May, might, could y must",
                "Decir cuán seguro estás de algo.",
                &["might / may", "must be", "can't be"],
                &["ingles/posibilidad.md"],
            )
            .lab("ingles-posibilidad")
            .phrases(&[
                ("It might rain tomorrow.", "Quizá llueva mañana."),
                (
                    "You must be Ana's brother.",
                    "Tú debes de ser el hermano de Ana.",
                ),
                ("That can't be true.", "Eso no puede ser verdad."),
                ("May I come in?", "¿Puedo pasar?"),
                ("She may be at work.", "Puede que esté en el trabajo."),
                ("He might not come.", "Puede que él no venga."),
                ("You should have called me.", "Deberías haberme llamado."),
                ("They must have forgotten.", "Deben de haberse olvidado."),
                ("Maybe she is stuck in traffic.", "Quizá está en un atasco."),
                ("It could be a mistake.", "Podría ser un error."),
            ]),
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
            .lab("ingles-pasado-perfecto")
            .phrases(&[
                (
                    "The train had left when I arrived.",
                    "El tren se había ido cuando llegué.",
                ),
                ("I had never flown before.", "Nunca había volado."),
                ("She had already eaten.", "Ella ya había comido."),
                (
                    "I realized I had lost my passport.",
                    "Me di cuenta de que había perdido el pasaporte.",
                ),
                (
                    "By the time we got there, it had closed.",
                    "Para cuando llegamos, había cerrado.",
                ),
                (
                    "They had been waiting for an hour.",
                    "Llevaban una hora esperando.",
                ),
                (
                    "He told me he had seen the film.",
                    "Me dijo que había visto la película.",
                ),
                (
                    "We hadn't met before that day.",
                    "No nos conocíamos antes de ese día.",
                ),
                (
                    "Had you studied English before?",
                    "¿Habías estudiado inglés antes?",
                ),
                (
                    "I was tired because I hadn't slept.",
                    "Estaba cansado porque no había dormido.",
                ),
            ]),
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
            .lab("ingles-condicional-3")
            .phrases(&[
                (
                    "If I had known, I would have come.",
                    "Si lo hubiera sabido, habría venido.",
                ),
                (
                    "We could have won the game.",
                    "Podríamos haber ganado el partido.",
                ),
                ("I wish I had studied more.", "Ojalá hubiera estudiado más."),
                (
                    "I should have listened to you.",
                    "Debería haberte escuchado.",
                ),
                ("What would you have done?", "¿Qué habrías hecho tú?"),
                (
                    "If you had asked, I would have helped.",
                    "Si lo hubieras pedido, te habría ayudado.",
                ),
                ("She wouldn't have said that.", "Ella no habría dicho eso."),
                ("It could have been worse.", "Podría haber sido peor."),
                (
                    "If we had left earlier, we'd be there now.",
                    "Si hubiéramos salido antes, ya estaríamos allí.",
                ),
                (
                    "I regret not going to the party.",
                    "Me arrepiento de no haber ido a la fiesta.",
                ),
            ]),
            lesson(
                "pasiva",
                "La voz pasiva",
                "Cuando importa más lo que pasó que quién lo hizo.",
                &["to be + participio", "by", "«se» impersonal"],
                &["ingles/pasiva.md"],
            )
            .lab("ingles-pasiva")
            .phrases(&[
                ("My bike was stolen yesterday.", "Ayer me robaron la bici."),
                (
                    "English is spoken all over the world.",
                    "El inglés se habla en todo el mundo.",
                ),
                (
                    "This house was built in 1900.",
                    "Esta casa se construyó en 1900.",
                ),
                (
                    "The meeting has been cancelled.",
                    "La reunión se ha cancelado.",
                ),
                (
                    "The road is being repaired.",
                    "Están reparando la carretera.",
                ),
                (
                    "The results will be published on Monday.",
                    "Los resultados se publicarán el lunes.",
                ),
                (
                    "The book was written by a friend.",
                    "El libro fue escrito por un amigo.",
                ),
                (
                    "I was given a second chance.",
                    "Me dieron una segunda oportunidad.",
                ),
                ("It can't be changed.", "No se puede cambiar."),
                ("I need to have my hair cut.", "Necesito cortarme el pelo."),
            ]),
            lesson(
                "estilo-indirecto",
                "Contar lo que alguien dijo",
                "Estilo indirecto: he said that...",
                &["un paso atrás", "if", "told"],
                &["ingles/estilo_indirecto.md"],
            )
            .lab("ingles-estilo-indirecto")
            .phrases(&[
                ("He said he was busy.", "Dijo que estaba ocupado."),
                ("She told me to wait.", "Ella me dijo que esperara."),
                (
                    "They asked me where I lived.",
                    "Me preguntaron dónde vivía.",
                ),
                ("He asked if I was ready.", "Preguntó si estaba listo."),
                ("She said she would call me.", "Dijo que me llamaría."),
                ("I told him not to worry.", "Le dije que no se preocupara."),
                (
                    "He said he had lost his keys.",
                    "Dijo que había perdido las llaves.",
                ),
                (
                    "Do you know where the station is?",
                    "¿Sabes dónde está la estación?",
                ),
                ("She asked me what I wanted.", "Me preguntó qué quería."),
                (
                    "They said they couldn't come.",
                    "Dijeron que no podían venir.",
                ),
            ]),
            lesson(
                "falsos-amigos",
                "Falsos amigos",
                "Palabras que se parecen al español y significan otra cosa.",
                &["falso amigo", "actually", "make / do"],
                &["ingles/falsos_amigos.md"],
            )
            .lab("ingles-falsos-amigos")
            .phrases(&[
                ("Actually, I prefer tea.", "En realidad, prefiero el té."),
                ("She was very embarrassed.", "Ella estaba muy avergonzada."),
                (
                    "I borrowed this book from the library.",
                    "Saqué este libro de la biblioteca.",
                ),
                (
                    "I didn't realize it was so late.",
                    "No me di cuenta de que era tan tarde.",
                ),
                ("I made a mistake.", "Cometí un error."),
                ("Can you do me a favor?", "¿Puedes hacerme un favor?"),
                (
                    "I attended the meeting yesterday.",
                    "Asistí a la reunión ayer.",
                ),
                ("Can I borrow your pen?", "¿Me prestas tu bolígrafo?"),
                ("Remind me to call her.", "Recuérdame que la llame."),
                ("I have a cold.", "Estoy resfriado."),
            ]),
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
            .lab("ingles-vocabulario-tecnico")
            .phrases(&[
                (
                    "This function is deprecated.",
                    "Esta función está obsoleta.",
                ),
                (
                    "The build is broken again.",
                    "La compilación está rota otra vez.",
                ),
                ("We deploy every Friday.", "Desplegamos todos los viernes."),
                (
                    "The function returns a string.",
                    "La función devuelve una cadena.",
                ),
                (
                    "I found a workaround.",
                    "Encontré una solución provisional.",
                ),
                (
                    "This feature is missing a test.",
                    "A esta funcionalidad le falta una prueba.",
                ),
                ("Run the script again.", "Ejecuta el script otra vez."),
                ("The loop never ends.", "El bucle nunca termina."),
                (
                    "The server handles many requests.",
                    "El servidor gestiona muchas peticiones.",
                ),
                ("Merge your branch into main.", "Fusiona tu rama en main."),
            ]),
            lesson(
                "leer-errores",
                "Leer errores y documentación",
                "Entender un mensaje de error y las instrucciones de una guía.",
                &["must / should / may", "unable to", "such as"],
                &["ingles/leer_errores.md"],
            )
            .lab("ingles-leer-errores")
            .phrases(&[
                (
                    "Make sure that the server is running.",
                    "Asegúrate de que el servidor está en marcha.",
                ),
                ("The file does not exist.", "El archivo no existe."),
                (
                    "Permission denied. Try again.",
                    "Permiso denegado. Inténtalo de nuevo.",
                ),
                (
                    "By default, the port is 8080.",
                    "Por defecto, el puerto es 8080.",
                ),
                (
                    "Use this option instead of the old one.",
                    "Usa esta opción en lugar de la antigua.",
                ),
                (
                    "The variable is not defined.",
                    "La variable no está definida.",
                ),
                (
                    "Keep in mind that this may take a while.",
                    "Ten en cuenta que esto puede tardar.",
                ),
                (
                    "You must restart the computer.",
                    "Debes reiniciar el ordenador.",
                ),
                (
                    "Otherwise, the changes will be lost.",
                    "De lo contrario, se perderán los cambios.",
                ),
                (
                    "Did you mean to delete this file?",
                    "¿Querías borrar este archivo?",
                ),
            ]),
            lesson(
                "escribir-equipo",
                "Commits, issues y mensajes",
                "Escribir en inglés a tu equipo, corto y claro.",
                &["imperativo en commits", "steps to reproduce", "LGTM"],
                &["ingles/escribir_equipo.md"],
            )
            .lab("ingles-escribir-equipo")
            .phrases(&[
                (
                    "Fix crash when the list is empty.",
                    "Corrige el cierre cuando la lista está vacía.",
                ),
                (
                    "The app crashes when I open a file.",
                    "La aplicación se cierra al abrir un archivo.",
                ),
                (
                    "Could you take a look at this?",
                    "¿Podrías echarle un vistazo a esto?",
                ),
                ("I'm looking into it.", "Lo estoy investigando."),
                ("Looks good to me.", "Por mí, está bien."),
                ("I'll get back to you tomorrow.", "Te responderé mañana."),
                (
                    "Could we rename this variable?",
                    "¿Podríamos renombrar esta variable?",
                ),
                ("Thanks for your review.", "Gracias por tu revisión."),
                (
                    "I can't reproduce the problem.",
                    "No puedo reproducir el problema.",
                ),
                (
                    "Let me know if you have any questions.",
                    "Avísame si tienes alguna duda.",
                ),
            ]),
            lesson(
                "reuniones",
                "Hablar en una reunión",
                "La reunión diaria, dar tu opinión y pedir que repitan.",
                &["stand-up", "blocked", "on the same page"],
                &["ingles/reuniones.md"],
            )
            .lab("ingles-reuniones")
            .phrases(&[
                (
                    "Yesterday I finished the login page.",
                    "Ayer terminé la página de inicio de sesión.",
                ),
                (
                    "Today I'm going to write the tests.",
                    "Hoy voy a escribir las pruebas.",
                ),
                (
                    "I'm blocked by a network problem.",
                    "Estoy bloqueado por un problema de red.",
                ),
                (
                    "Sorry, could you say that again?",
                    "Perdón, ¿podrías repetirlo?",
                ),
                ("That makes sense.", "Tiene sentido."),
                (
                    "I have a question about the design.",
                    "Tengo una duda sobre el diseño.",
                ),
                ("It will take about two days.", "Tardará unos dos días."),
                ("Can I add something?", "¿Puedo añadir algo?"),
                ("You're on mute.", "Tienes el micrófono apagado."),
                (
                    "What are the next steps?",
                    "¿Cuáles son los siguientes pasos?",
                ),
            ]),
            lesson(
                "entrevista",
                "Una entrevista de trabajo",
                "Presentarte, contar un proyecto y responder con ejemplos.",
                &["Tell me about yourself", "STAR", "strength / weakness"],
                &["ingles/entrevista.md"],
            )
            .lab("ingles-entrevista")
            .phrases(&[
                (
                    "I have three years of experience.",
                    "Tengo tres años de experiencia.",
                ),
                ("I'm looking for a new challenge.", "Busco un nuevo reto."),
                (
                    "I've worked with Python and SQL.",
                    "He trabajado con Python y SQL.",
                ),
                (
                    "I built a booking system for a hotel.",
                    "Creé un sistema de reservas para un hotel.",
                ),
                (
                    "Why do you want to work here?",
                    "¿Por qué quieres trabajar aquí?",
                ),
                (
                    "That's a good question. Let me think.",
                    "Buena pregunta. Déjame pensar.",
                ),
                (
                    "I learn quickly and I enjoy teamwork.",
                    "Aprendo rápido y me gusta el trabajo en equipo.",
                ),
                (
                    "I haven't used it, but I can learn it.",
                    "No lo he usado, pero puedo aprenderlo.",
                ),
                (
                    "How big is the team?",
                    "¿Cuántas personas hay en el equipo?",
                ),
                ("Thank you for your time.", "Gracias por su tiempo."),
            ]),
        ],
    ),
];
