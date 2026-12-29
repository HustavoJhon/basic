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
        "vocabulario-1",
        "Vocabulario esencial",
        Fundamentals,
        &[
            lesson(
                "v-familia",
                "La familia y las personas",
                "Nombrar a tu familia y a la gente que te rodea.",
                &["parents", "in-law", "sibling"],
                &["ingles/v_familia.md"],
            )
            .lab("ingles-v-familia")
            .phrases(&[
                ("mother", "madre"),
                ("father", "padre"),
                ("parents", "padres"),
                ("brother", "hermano"),
                ("sister", "hermana"),
                ("son", "hijo"),
                ("daughter", "hija"),
                ("grandmother", "abuela"),
                ("grandfather", "abuelo"),
                ("uncle", "tío"),
                ("aunt", "tía"),
                ("cousin", "primo"),
                ("nephew", "sobrino"),
                ("niece", "sobrina"),
                ("husband", "marido"),
                ("wife", "esposa"),
                ("friend", "amigo"),
                ("neighbor", "vecino"),
                ("baby", "bebé"),
                ("teenager", "adolescente"),
                ("adult", "adulto"),
                ("boyfriend", "novio"),
                ("girlfriend", "novia"),
                ("guest", "invitado"),
                ("My aunt has three daughters.", "Mi tía tiene tres hijas."),
                ("Are you married?", "¿Estás casado?"),
                ("He is my best friend.", "Es mi mejor amigo."),
                (
                    "My grandparents live with us.",
                    "Mis abuelos viven con nosotros.",
                ),
                (
                    "Our neighbors are very friendly.",
                    "Nuestros vecinos son muy simpáticos.",
                ),
                (
                    "I have a brother and a sister.",
                    "Tengo un hermano y una hermana.",
                ),
                ("Her husband is a doctor.", "Su marido es médico."),
                ("How many cousins do you have?", "¿Cuántos primos tienes?"),
            ]),
            lesson(
                "v-casa",
                "La casa y los muebles",
                "Las habitaciones, los muebles y las cosas de casa.",
                &["home / house", "furniture", "upstairs / downstairs"],
                &["ingles/v_casa.md"],
            )
            .lab("ingles-v-casa")
            .phrases(&[
                ("kitchen", "cocina"),
                ("bedroom", "dormitorio"),
                ("bathroom", "baño"),
                ("living room", "sala de estar"),
                ("garden", "jardín"),
                ("stairs", "escaleras"),
                ("roof", "tejado"),
                ("floor", "suelo"),
                ("wall", "pared"),
                ("window", "ventana"),
                ("door", "puerta"),
                ("table", "mesa"),
                ("chair", "silla"),
                ("bed", "cama"),
                ("lamp", "lámpara"),
                ("mirror", "espejo"),
                ("shelf", "estante"),
                ("fridge", "nevera"),
                ("oven", "horno"),
                ("washing machine", "lavadora"),
                ("blanket", "manta"),
                ("pillow", "almohada"),
                ("towel", "toalla"),
                ("key", "llave"),
                (
                    "The kitchen is next to the living room.",
                    "La cocina está al lado de la sala.",
                ),
                (
                    "There is a mirror on the wall.",
                    "Hay un espejo en la pared.",
                ),
                ("I need a clean towel.", "Necesito una toalla limpia."),
                (
                    "The bedrooms are upstairs.",
                    "Los dormitorios están arriba.",
                ),
                ("Put the milk in the fridge.", "Pon la leche en la nevera."),
                ("The window is open.", "La ventana está abierta."),
                (
                    "Where are the house keys?",
                    "¿Dónde están las llaves de casa?",
                ),
                ("This bed is very comfortable.", "Esta cama es muy cómoda."),
            ]),
            lesson(
                "v-comida",
                "Comida y bebida",
                "Alimentos, bebidas y comidas del día.",
                &[
                    "meal",
                    "breakfast, lunch, dinner",
                    "a slice of / a glass of",
                ],
                &["ingles/v_comida.md"],
            )
            .lab("ingles-v-comida")
            .phrases(&[
                ("bread", "pan"),
                ("rice", "arroz"),
                ("egg", "huevo"),
                ("cheese", "queso"),
                ("meat", "carne"),
                ("chicken", "pollo"),
                ("beef", "carne de vaca"),
                ("pork", "cerdo"),
                ("fish", "pescado"),
                ("vegetables", "verduras"),
                ("potato", "patata"),
                ("onion", "cebolla"),
                ("carrot", "zanahoria"),
                ("lettuce", "lechuga"),
                ("apple", "manzana"),
                ("orange", "naranja"),
                ("strawberry", "fresa"),
                ("soup", "sopa"),
                ("water", "agua"),
                ("juice", "zumo"),
                ("milk", "leche"),
                ("beer", "cerveza"),
                ("wine", "vino"),
                ("salt", "sal"),
                ("sugar", "azúcar"),
                ("oil", "aceite"),
                ("butter", "mantequilla"),
                ("I have eggs for breakfast.", "Desayuno huevos."),
                ("Would you like some cheese?", "¿Quieres un poco de queso?"),
                ("A glass of water, please.", "Un vaso de agua, por favor."),
                ("This soup needs more salt.", "A esta sopa le falta sal."),
                ("I don't eat meat.", "No como carne."),
                (
                    "The strawberries are delicious.",
                    "Las fresas están deliciosas.",
                ),
                ("We need bread and milk.", "Necesitamos pan y leche."),
                ("Dinner is ready.", "La cena está lista."),
            ]),
            lesson(
                "v-ropa",
                "Ropa y colores",
                "Qué llevas puesto, de qué color y de qué talla.",
                &["wear", "clothes", "a pair of"],
                &["ingles/v_ropa.md"],
            )
            .lab("ingles-v-ropa")
            .phrases(&[
                ("shirt", "camisa"),
                ("trousers", "pantalones"),
                ("dress", "vestido"),
                ("skirt", "falda"),
                ("coat", "abrigo"),
                ("jacket", "chaqueta"),
                ("sweater", "jersey"),
                ("shoes", "zapatos"),
                ("boots", "botas"),
                ("socks", "calcetines"),
                ("hat", "sombrero"),
                ("scarf", "bufanda"),
                ("gloves", "guantes"),
                ("belt", "cinturón"),
                ("glasses", "gafas"),
                ("black", "negro"),
                ("white", "blanco"),
                ("red", "rojo"),
                ("blue", "azul"),
                ("green", "verde"),
                ("yellow", "amarillo"),
                ("brown", "marrón"),
                ("gray", "gris"),
                ("purple", "morado"),
                ("pink", "rosa"),
                ("She is wearing a red dress.", "Ella lleva un vestido rojo."),
                (
                    "These shoes are too small.",
                    "Estos zapatos son demasiado pequeños.",
                ),
                ("I need a warm coat.", "Necesito un abrigo que caliente."),
                ("What size are you?", "¿Qué talla usas?"),
                ("He never wears a hat.", "Él nunca lleva sombrero."),
                (
                    "My favorite color is green.",
                    "Mi color favorito es el verde.",
                ),
                (
                    "Put on your gloves. It's cold.",
                    "Ponte los guantes. Hace frío.",
                ),
                ("I like your new jacket.", "Me gusta tu chaqueta nueva."),
            ]),
            lesson(
                "v-cuerpo",
                "El cuerpo y la salud",
                "Partes del cuerpo y cómo decir qué te duele.",
                &["my, no the", "-ache", "hurt"],
                &["ingles/v_cuerpo.md"],
            )
            .lab("ingles-v-cuerpo")
            .phrases(&[
                ("head", "cabeza"),
                ("face", "cara"),
                ("eye", "ojo"),
                ("ear", "oreja"),
                ("nose", "nariz"),
                ("mouth", "boca"),
                ("tooth", "diente"),
                ("neck", "cuello"),
                ("shoulder", "hombro"),
                ("arm", "brazo"),
                ("hand", "mano"),
                ("finger", "dedo de la mano"),
                ("back", "espalda"),
                ("stomach", "estómago"),
                ("leg", "pierna"),
                ("knee", "rodilla"),
                ("foot", "pie"),
                ("toe", "dedo del pie"),
                ("headache", "dolor de cabeza"),
                ("fever", "fiebre"),
                ("cough", "tos"),
                ("cold", "resfriado"),
                ("flu", "gripe"),
                ("medicine", "medicina"),
                ("doctor", "médico"),
                ("nurse", "enfermera"),
                ("My head hurts.", "Me duele la cabeza."),
                ("I have a cold and a cough.", "Tengo un resfriado y tos."),
                ("She has blue eyes.", "Ella tiene los ojos azules."),
                (
                    "Wash your hands before dinner.",
                    "Lávate las manos antes de cenar.",
                ),
                ("Do you have a fever?", "¿Tienes fiebre?"),
                (
                    "Take this medicine twice a day.",
                    "Toma esta medicina dos veces al día.",
                ),
                (
                    "My knee hurts when I run.",
                    "Me duele la rodilla cuando corro.",
                ),
                ("You need to see a doctor.", "Tienes que ir al médico."),
            ]),
            lesson(
                "v-ciudad",
                "La ciudad",
                "Edificios, calles y transporte.",
                &["on foot", "square", "downtown"],
                &["ingles/v_ciudad.md"],
            )
            .lab("ingles-v-ciudad")
            .phrases(&[
                ("street", "calle"),
                ("square", "plaza"),
                ("bridge", "puente"),
                ("park", "parque"),
                ("hospital", "hospital"),
                ("library", "biblioteca"),
                ("bookshop", "librería"),
                ("bakery", "panadería"),
                ("supermarket", "supermercado"),
                ("church", "iglesia"),
                ("museum", "museo"),
                ("town hall", "ayuntamiento"),
                ("police station", "comisaría"),
                ("car", "coche"),
                ("bus", "autobús"),
                ("train", "tren"),
                ("bicycle", "bicicleta"),
                ("plane", "avión"),
                ("ship", "barco"),
                ("bus stop", "parada de autobús"),
                ("station", "estación"),
                ("traffic light", "semáforo"),
                ("crossroads", "cruce"),
                ("ticket", "billete"),
                ("driver", "conductor"),
                (
                    "The library is on this street.",
                    "La biblioteca está en esta calle.",
                ),
                ("I go to work by train.", "Voy al trabajo en tren."),
                ("Stop at the traffic light.", "Para en el semáforo."),
                (
                    "Where is the bus stop?",
                    "¿Dónde está la parada de autobús?",
                ),
                ("The museum is closed today.", "El museo está cerrado hoy."),
                ("We can go on foot.", "Podemos ir a pie."),
                ("Two tickets, please.", "Dos billetes, por favor."),
                (
                    "There is a bridge over the river.",
                    "Hay un puente sobre el río.",
                ),
            ]),
            lesson(
                "v-clima",
                "El tiempo y la naturaleza",
                "El clima, las estaciones y el paisaje.",
                &["it", "weather", "-y"],
                &["ingles/v_clima.md"],
            )
            .lab("ingles-v-clima")
            .phrases(&[
                ("sun", "sol"),
                ("rain", "lluvia"),
                ("snow", "nieve"),
                ("wind", "viento"),
                ("cloud", "nube"),
                ("storm", "tormenta"),
                ("fog", "niebla"),
                ("sunny", "soleado"),
                ("cloudy", "nublado"),
                ("windy", "con viento"),
                ("spring", "primavera"),
                ("summer", "verano"),
                ("autumn", "otoño"),
                ("winter", "invierno"),
                ("sea", "mar"),
                ("beach", "playa"),
                ("river", "río"),
                ("lake", "lago"),
                ("mountain", "montaña"),
                ("forest", "bosque"),
                ("tree", "árbol"),
                ("flower", "flor"),
                ("grass", "hierba"),
                ("island", "isla"),
                ("sky", "cielo"),
                ("moon", "luna"),
                ("star", "estrella"),
                ("What's the weather like today?", "¿Qué tiempo hace hoy?"),
                ("It's windy but sunny.", "Hace viento, pero hace sol."),
                ("It snows a lot in winter.", "Nieva mucho en invierno."),
                (
                    "The sky is full of stars.",
                    "El cielo está lleno de estrellas.",
                ),
                (
                    "We swim in the lake in summer.",
                    "Nadamos en el lago en verano.",
                ),
                ("There is a storm tonight.", "Hay una tormenta esta noche."),
                (
                    "The trees are green in spring.",
                    "Los árboles están verdes en primavera.",
                ),
                ("The island is very small.", "La isla es muy pequeña."),
            ]),
            lesson(
                "v-verbos",
                "Verbos de todos los días",
                "Los verbos que más vas a usar.",
                &["make / do", "bring / take", "listen to"],
                &["ingles/v_verbos.md"],
            )
            .lab("ingles-v-verbos")
            .phrases(&[
                ("open", "abrir"),
                ("close", "cerrar"),
                ("buy", "comprar"),
                ("sell", "vender"),
                ("pay", "pagar"),
                ("give", "dar"),
                ("send", "enviar"),
                ("bring", "traer"),
                ("wait", "esperar"),
                ("walk", "caminar"),
                ("run", "correr"),
                ("drive", "conducir"),
                ("sleep", "dormir"),
                ("wash", "lavar"),
                ("clean", "limpiar"),
                ("cook", "cocinar"),
                ("speak", "hablar"),
                ("ask", "preguntar"),
                ("answer", "responder"),
                ("listen", "escuchar"),
                ("read", "leer"),
                ("write", "escribir"),
                ("think", "pensar"),
                ("know", "saber"),
                ("learn", "aprender"),
                ("teach", "enseñar"),
                ("forget", "olvidar"),
                ("remember", "recordar"),
                ("choose", "elegir"),
                ("try", "intentar"),
                (
                    "I listen to music at work.",
                    "Escucho música en el trabajo.",
                ),
                ("Can I ask a question?", "¿Puedo hacer una pregunta?"),
                ("Wait for me, please.", "Espérame, por favor."),
                ("Don't forget your umbrella.", "No olvides el paraguas."),
                ("I want to learn to drive.", "Quiero aprender a conducir."),
                ("They sell fresh fruit.", "Venden fruta fresca."),
                ("Try this cake.", "Prueba esta tarta."),
                (
                    "Remember to close the door.",
                    "Acuérdate de cerrar la puerta.",
                ),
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
        "lecturas-1",
        "Lecturas fáciles",
        Basic,
        &[
            lesson(
                "r-lunes",
                "El lunes de Emma",
                "Una rutina de trabajo, en presente simple.",
                &["however", "on her way", "to be late"],
                &["ingles/r_lunes.md"],
            )
            .lab("ingles-r-lunes")
            .phrases(&[
                ("Emma is a nurse.", "Emma es enfermera."),
                (
                    "She lives in a small flat near the hospital.",
                    "Vive en un piso pequeño cerca del hospital.",
                ),
                (
                    "She usually walks to work.",
                    "Normalmente va andando al trabajo.",
                ),
                (
                    "He knows all his customers by name.",
                    "Conoce a todos sus clientes por su nombre.",
                ),
                (
                    "The work is hard, but she loves it.",
                    "El trabajo es duro, pero le encanta.",
                ),
                (
                    "In the evening she cooks and calls her sister.",
                    "Por la noche cocina y llama a su hermana.",
                ),
                (
                    "However, this Monday is different.",
                    "Sin embargo, este lunes es diferente.",
                ),
                ("It is nine o'clock!", "¡Son las nueve!"),
            ]),
            lesson(
                "r-gato",
                "El gato del tercer piso",
                "Descripciones, lugares y there is.",
                &["there is / there are", "belong to", "knock on"],
                &["ingles/r_gato.md"],
            )
            .lab("ingles-r-gato")
            .phrases(&[
                (
                    "He is big, quiet and a little fat.",
                    "Es grande, callado y un poco gordo.",
                ),
                (
                    "Nobody knows his real name.",
                    "Nadie sabe su verdadero nombre.",
                ),
                (
                    "In the morning he sits on the stairs.",
                    "Por la mañana se sienta en las escaleras.",
                ),
                (
                    "Tom gives him fish and calls him Tiger.",
                    "Tom le da pescado y lo llama Tigre.",
                ),
                (
                    "In the evening he sleeps on my sofa.",
                    "Por la noche duerme en mi sofá.",
                ),
                (
                    "It says: Please don't feed my cat.",
                    "Dice: Por favor, no den de comer a mi gato.",
                ),
                ("He is on a diet.", "Está a dieta."),
                (
                    "Now we all understand why he is so happy.",
                    "Ahora todos entendemos por qué es tan feliz.",
                ),
            ]),
            lesson(
                "r-restaurante",
                "Cena para dos",
                "Un diálogo en un restaurante.",
                &["I'd like", "bill", "I'm allergic to"],
                &["ingles/r_restaurante.md"],
            )
            .lab("ingles-r-restaurante")
            .phrases(&[
                ("Do you have a reservation?", "¿Tienen reserva?"),
                ("Follow me, please.", "Síganme, por favor."),
                (
                    "I'd like the tomato soup and the fish, please.",
                    "Quisiera la sopa de tomate y el pescado, por favor.",
                ),
                ("I'm allergic to milk.", "Tengo alergia a la leche."),
                (
                    "Perfect. I'll have the salad, then.",
                    "Perfecto. Entonces tomaré la ensalada.",
                ),
                (
                    "A bottle of water, please.",
                    "Una botella de agua, por favor.",
                ),
                ("Is everything all right?", "¿Está todo bien?"),
                (
                    "Of course. Cash or card?",
                    "Por supuesto. ¿En efectivo o con tarjeta?",
                ),
            ]),
            lesson(
                "r-correo",
                "Un correo desde Dublín",
                "Un correo informal sobre una estancia en el extranjero.",
                &["miss", "host family", "can't wait to"],
                &["ingles/r_correo.md"],
            )
            .lab("ingles-r-correo")
            .phrases(&[
                (
                    "I'm staying with a host family for a month.",
                    "Me alojo con una familia durante un mes.",
                ),
                (
                    "I smile and say \"yes\" to everything.",
                    "Sonrío y digo «sí» a todo.",
                ),
                (
                    "That is why I now have a piano lesson on Fridays.",
                    "Por eso ahora tengo clase de piano los viernes.",
                ),
                (
                    "My school is in the city center.",
                    "Mi escuela está en el centro.",
                ),
                ("It's the best exercise.", "Es el mejor ejercicio."),
                (
                    "It rains, then it's sunny, then it rains again.",
                    "Llueve, luego hace sol y luego vuelve a llover.",
                ),
                ("I always carry an umbrella.", "Siempre llevo un paraguas."),
                ("I can't wait to see you!", "¡Tengo muchas ganas de verte!"),
            ]),
            lesson(
                "r-mercado",
                "El mercado del sábado",
                "Compras, precios y cantidades.",
                &["how much", "cheap / expensive", "a kilo of"],
                &["ingles/r_mercado.md"],
            )
            .lab("ingles-r-mercado")
            .phrases(&[
                (
                    "Every Saturday, Omar goes to the market with a list.",
                    "Todos los sábados, Omar va al mercado con una lista.",
                ),
                (
                    "Today he needs eggs, onions and a kilo of tomatoes.",
                    "Hoy necesita huevos, cebollas y un kilo de tomates.",
                ),
                (
                    "He has twenty dollars and no more.",
                    "Tiene veinte dólares y nada más.",
                ),
                ("That's a bit expensive.", "Es un poco caro."),
                (
                    "\"I'll take two kilos,\" he says.",
                    "Me llevo dos kilos —dice.",
                ),
                (
                    "Next to her there is a boy with some old books.",
                    "A su lado hay un chico con unos libros viejos.",
                ),
                (
                    "\"Where are the eggs?\" asks his wife.",
                    "¿Dónde están los huevos? —pregunta su mujer.",
                ),
                (
                    "\"We can read about eggs,\" he says.",
                    "Podemos leer sobre huevos —dice.",
                ),
            ]),
            lesson(
                "r-vecina",
                "La nueva vecina",
                "Personas, gustos y primeras impresiones.",
                &["on the other side", "too", "borrow"],
                &["ingles/r_vecina.md"],
            )
            .lab("ingles-r-vecina")
            .phrases(&[
                (
                    "Daniel works at home, and he likes silence.",
                    "Daniel trabaja en casa y le gusta el silencio.",
                ),
                (
                    "His new neighbor, Rosa, plays the drums.",
                    "Su nueva vecina, Rosa, toca la batería.",
                ),
                (
                    "On Monday she plays for two hours.",
                    "El lunes toca durante dos horas.",
                ),
                (
                    "On Wednesday he buys headphones.",
                    "El miércoles se compra unos auriculares.",
                ),
                (
                    "It's Rosa, with a chocolate cake.",
                    "Es Rosa, con una tarta de chocolate.",
                ),
                (
                    "What time do you finish work?",
                    "¿A qué hora terminas de trabajar?",
                ),
                (
                    "Great. I can start at six.",
                    "Genial. Puedo empezar a las seis.",
                ),
                (
                    "At six he takes off his headphones and listens.",
                    "A las seis se quita los auriculares y escucha.",
                ),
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
        "vocabulario-2",
        "Vocabulario para cada situación",
        Intermediate,
        &[
            lesson(
                "v-viajes",
                "Viajes y aeropuertos",
                "Billetes, maletas, hoteles y retrasos.",
                &["trip / travel / journey", "luggage", "boarding pass"],
                &["ingles/v_viajes.md"],
            )
            .lab("ingles-v-viajes")
            .phrases(&[
                ("flight", "vuelo"),
                ("airport", "aeropuerto"),
                ("passport", "pasaporte"),
                ("luggage", "equipaje"),
                ("suitcase", "maleta"),
                ("gate", "puerta de embarque"),
                ("boarding pass", "tarjeta de embarque"),
                ("customs", "aduana"),
                ("delay", "retraso"),
                ("one-way ticket", "billete de ida"),
                ("round trip", "viaje de ida y vuelta"),
                ("seat", "asiento"),
                ("aisle", "pasillo del avión"),
                ("booking", "reserva"),
                ("single room", "habitación individual"),
                ("double room", "habitación doble"),
                ("reception", "recepción"),
                ("abroad", "en el extranjero"),
                ("map", "mapa"),
                ("guide", "guía"),
                ("tourist", "turista"),
                ("souvenir", "recuerdo de un viaje"),
                ("currency", "moneda de un país"),
                ("My flight is delayed.", "Mi vuelo tiene retraso."),
                (
                    "I'd like to book a double room.",
                    "Quisiera reservar una habitación doble.",
                ),
                (
                    "Can I have a window seat, please?",
                    "¿Me da un asiento de ventanilla, por favor?",
                ),
                ("Is breakfast included?", "¿El desayuno está incluido?"),
                (
                    "We are going abroad this summer.",
                    "Este verano nos vamos al extranjero.",
                ),
                ("I missed my connection.", "He perdido el enlace."),
                ("How many suitcases do you have?", "¿Cuántas maletas lleva?"),
                ("Have a good trip!", "¡Buen viaje!"),
            ]),
            lesson(
                "v-compras",
                "Compras y dinero",
                "Pagar, devolver y hablar de precios.",
                &["sale", "receipt", "afford"],
                &["ingles/v_compras.md"],
            )
            .lab("ingles-v-compras")
            .phrases(&[
                ("price", "precio"),
                ("sale", "rebajas"),
                ("discount", "descuento"),
                ("size", "talla"),
                ("fitting room", "probador"),
                ("receipt", "recibo"),
                ("refund", "reembolso"),
                ("customer", "cliente"),
                ("shop assistant", "dependiente"),
                ("queue", "cola"),
                ("bag", "bolsa"),
                ("cheap", "barato"),
                ("expensive", "caro"),
                ("cash", "dinero en efectivo"),
                ("credit card", "tarjeta de crédito"),
                ("coin", "moneda"),
                ("bill", "billete o factura"),
                ("change", "cambio"),
                ("bank account", "cuenta bancaria"),
                ("debt", "deuda"),
                ("tax", "impuesto"),
                ("salary", "sueldo"),
                ("to save", "ahorrar"),
                ("to spend", "gastar"),
                ("to owe", "deber dinero"),
                ("I'm just looking, thanks.", "Solo estoy mirando, gracias."),
                ("Can I try it on?", "¿Me lo puedo probar?"),
                (
                    "Do you have a bigger size?",
                    "¿Tienen una talla más grande?",
                ),
                (
                    "I'd like a refund.",
                    "Quisiera que me devolvieran el dinero.",
                ),
                (
                    "I can't afford a new car.",
                    "No puedo permitirme un coche nuevo.",
                ),
                ("Keep the receipt.", "Guarda el recibo."),
                (
                    "She saves money every month.",
                    "Ella ahorra dinero todos los meses.",
                ),
                ("You owe me ten dollars.", "Me debes diez dólares."),
            ]),
            lesson(
                "v-trabajo",
                "El trabajo y los estudios",
                "Profesiones, oficina, estudios y horarios.",
                &["work / job", "to be fired", "deadline"],
                &["ingles/v_trabajo.md"],
            )
            .lab("ingles-v-trabajo")
            .phrases(&[
                ("job", "empleo"),
                ("boss", "jefe"),
                ("coworker", "compañero de trabajo"),
                ("company", "empresa"),
                ("office", "oficina"),
                ("meeting", "reunión"),
                ("schedule", "horario"),
                ("deadline", "fecha límite"),
                ("full-time", "a jornada completa"),
                ("part-time", "a media jornada"),
                ("to hire", "contratar"),
                ("to fire", "despedir"),
                ("to quit", "dejar el trabajo"),
                ("unemployed", "en paro"),
                ("retired", "jubilado"),
                ("lawyer", "abogado"),
                ("engineer", "ingeniero"),
                ("cook", "cocinero"),
                ("waiter", "camarero"),
                ("accountant", "contable"),
                ("firefighter", "bombero"),
                ("plumber", "fontanero"),
                ("hairdresser", "peluquero"),
                ("degree", "carrera universitaria"),
                ("subject", "asignatura"),
                ("homework", "deberes"),
                ("grade", "nota"),
                ("to pass an exam", "aprobar un examen"),
                ("to fail an exam", "suspender un examen"),
                ("I work as an engineer.", "Trabajo como ingeniero."),
                (
                    "The deadline is on Friday.",
                    "La fecha límite es el viernes.",
                ),
                (
                    "She has a part-time job.",
                    "Ella tiene un trabajo a media jornada.",
                ),
                ("My boss is on vacation.", "Mi jefe está de vacaciones."),
                ("I passed all my exams.", "Aprobé todos los exámenes."),
                (
                    "They hired two new people.",
                    "Contrataron a dos personas nuevas.",
                ),
                (
                    "He quit his job last month.",
                    "Dejó su trabajo el mes pasado.",
                ),
                (
                    "What did you study at university?",
                    "¿Qué estudiaste en la universidad?",
                ),
            ]),
            lesson(
                "v-emociones",
                "Emociones y carácter",
                "Decir cómo te sientes y cómo es alguien.",
                &["feel", "get + adjetivo", "proud of"],
                &["ingles/v_emociones.md"],
            )
            .lab("ingles-v-emociones")
            .phrases(&[
                ("happy", "feliz"),
                ("sad", "triste"),
                ("angry", "enfadado"),
                ("worried", "preocupado"),
                ("nervous", "nervioso"),
                ("scared", "asustado"),
                ("excited", "ilusionado"),
                ("surprised", "sorprendido"),
                ("bored", "aburrido"),
                ("lonely", "solo y triste"),
                ("proud", "orgulloso"),
                ("jealous", "celoso"),
                ("ashamed", "avergonzado"),
                ("stressed", "estresado"),
                ("kind", "amable"),
                ("polite", "educado"),
                ("rude", "maleducado"),
                ("honest", "sincero"),
                ("selfish", "egoísta"),
                ("generous", "generoso"),
                ("brave", "valiente"),
                ("lazy", "perezoso"),
                ("patient", "paciente"),
                ("stubborn", "terco"),
                ("confident", "seguro de sí mismo"),
                ("clever", "listo"),
                ("I'm very proud of you.", "Estoy muy orgulloso de ti."),
                ("Don't get angry with me.", "No te enfades conmigo."),
                (
                    "She is worried about her job.",
                    "Está preocupada por su trabajo.",
                ),
                (
                    "He was rude to the waiter.",
                    "Fue maleducado con el camarero.",
                ),
                (
                    "I'm excited about the trip.",
                    "Estoy ilusionado con el viaje.",
                ),
                ("They got lost in the forest.", "Se perdieron en el bosque."),
                ("You need to be patient.", "Tienes que ser paciente."),
                (
                    "I feel lonely in this city.",
                    "Me siento solo en esta ciudad.",
                ),
            ]),
            lesson(
                "v-tecnologia",
                "Internet y aparatos",
                "Usar el móvil y el ordenador en inglés.",
                &["sign up / log in", "charge", "screen"],
                &["ingles/v_tecnologia.md"],
            )
            .lab("ingles-v-tecnologia")
            .phrases(&[
                ("phone", "teléfono"),
                ("laptop", "portátil"),
                ("keyboard", "teclado"),
                ("mouse", "ratón"),
                ("screen", "pantalla"),
                ("battery", "batería"),
                ("charger", "cargador"),
                ("headphones", "auriculares"),
                ("printer", "impresora"),
                ("speaker", "altavoz"),
                ("password", "contraseña"),
                ("username", "nombre de usuario"),
                ("file", "archivo"),
                ("folder", "carpeta"),
                ("link", "enlace"),
                ("email", "correo electrónico"),
                ("network", "red"),
                ("search engine", "buscador"),
                ("settings", "ajustes"),
                ("to download", "descargar"),
                ("to upload", "subir un archivo"),
                ("to delete", "borrar"),
                ("to share", "compartir"),
                ("to log in", "iniciar sesión"),
                ("to sign up", "registrarse"),
                ("to update", "actualizar"),
                ("I forgot my password.", "Olvidé mi contraseña."),
                (
                    "My phone is dead.",
                    "Mi teléfono se ha quedado sin batería.",
                ),
                ("Can I borrow your charger?", "¿Me prestas tu cargador?"),
                (
                    "Click on the link below.",
                    "Haz clic en el enlace de abajo.",
                ),
                (
                    "The file is too big to send.",
                    "El archivo es demasiado grande para enviarlo.",
                ),
                ("Turn down the volume.", "Baja el volumen."),
                (
                    "You need to update the app.",
                    "Tienes que actualizar la aplicación.",
                ),
                (
                    "What's the wifi password?",
                    "¿Cuál es la contraseña del wifi?",
                ),
            ]),
            lesson(
                "v-ocio",
                "Tiempo libre",
                "Deportes, aficiones y planes.",
                &["play / go / do", "hang out", "spare time"],
                &["ingles/v_ocio.md"],
            )
            .lab("ingles-v-ocio")
            .phrases(&[
                ("hobby", "afición"),
                ("game", "juego"),
                ("team", "equipo"),
                ("match", "partido"),
                ("to win", "ganar"),
                ("to lose", "perder"),
                ("to swim", "nadar"),
                ("to dance", "bailar"),
                ("to draw", "dibujar"),
                ("to paint", "pintar"),
                ("to sing", "cantar"),
                ("guitar", "guitarra"),
                ("hiking", "senderismo"),
                ("fishing", "pesca"),
                ("chess", "ajedrez"),
                ("movie", "película"),
                ("theater", "teatro"),
                ("concert", "concierto"),
                ("party", "fiesta"),
                ("birthday", "cumpleaños"),
                ("present", "regalo"),
                ("vacation", "vacaciones"),
                ("weekend", "fin de semana"),
                ("to invite", "invitar"),
                ("to have fun", "divertirse"),
                (
                    "What do you do in your free time?",
                    "¿Qué haces en tu tiempo libre?",
                ),
                (
                    "We go hiking every weekend.",
                    "Hacemos senderismo todos los fines de semana.",
                ),
                (
                    "Our team lost the match.",
                    "Nuestro equipo perdió el partido.",
                ),
                ("I'll buy you a coffee.", "Te invito a un café."),
                (
                    "She invited me to her party.",
                    "Ella me invitó a su fiesta.",
                ),
                ("Did you have fun?", "¿Te divertiste?"),
                (
                    "He plays chess with his father.",
                    "Juega al ajedrez con su padre.",
                ),
                (
                    "Happy birthday! This is for you.",
                    "¡Feliz cumpleaños! Esto es para ti.",
                ),
            ]),
            lesson(
                "v-animales",
                "Animales",
                "Mascotas, granja y animales salvajes.",
                &["pet", "wild", "bark / bite"],
                &["ingles/v_animales.md"],
            )
            .lab("ingles-v-animales")
            .phrases(&[
                ("dog", "perro"),
                ("cat", "gato"),
                ("bird", "pájaro"),
                ("rabbit", "conejo"),
                ("horse", "caballo"),
                ("cow", "vaca"),
                ("pig", "cerdo"),
                ("sheep", "oveja"),
                ("goat", "cabra"),
                ("duck", "pato"),
                ("mouse", "ratón"),
                ("lion", "león"),
                ("bear", "oso"),
                ("wolf", "lobo"),
                ("fox", "zorro"),
                ("monkey", "mono"),
                ("elephant", "elefante"),
                ("snake", "serpiente"),
                ("whale", "ballena"),
                ("shark", "tiburón"),
                ("frog", "rana"),
                ("bee", "abeja"),
                ("fly", "mosca"),
                ("ant", "hormiga"),
                ("spider", "araña"),
                ("butterfly", "mariposa"),
                ("wing", "ala"),
                ("tail", "cola de animal"),
                ("Do you have any pets?", "¿Tienes mascotas?"),
                (
                    "Her dog barks at everyone.",
                    "Su perro ladra a todo el mundo.",
                ),
                ("There are sheep on the hill.", "Hay ovejas en la colina."),
                ("I'm afraid of spiders.", "Me dan miedo las arañas."),
                ("The bear is eating honey.", "El oso está comiendo miel."),
                ("Don't worry, he doesn't bite.", "Tranquilo, no muerde."),
                (
                    "Whales are bigger than elephants.",
                    "Las ballenas son más grandes que los elefantes.",
                ),
                ("It's raining cats and dogs.", "Llueve a cántaros."),
            ]),
            lesson(
                "v-describir",
                "Palabras para describir",
                "Parejas de contrarios que sirven para casi todo.",
                &["contrario", "un-", "-less"],
                &["ingles/v_describir.md"],
            )
            .lab("ingles-v-describir")
            .phrases(&[
                ("easy", "fácil"),
                ("difficult", "difícil"),
                ("heavy", "pesado"),
                ("light", "ligero"),
                ("full", "lleno"),
                ("empty", "vacío"),
                ("clean", "limpio"),
                ("dirty", "sucio"),
                ("strong", "fuerte"),
                ("weak", "débil"),
                ("early", "temprano"),
                ("late", "tarde"),
                ("rich", "rico"),
                ("poor", "pobre"),
                ("noisy", "ruidoso"),
                ("quiet", "silencioso"),
                ("safe", "seguro"),
                ("dangerous", "peligroso"),
                ("deep", "profundo"),
                ("shallow", "poco profundo"),
                ("wide", "ancho"),
                ("narrow", "estrecho"),
                ("wet", "mojado"),
                ("dry", "seco"),
                ("almost", "casi"),
                ("enough", "suficiente"),
                ("only", "solo"),
                ("together", "juntos"),
                (
                    "This box is too heavy for me.",
                    "Esta caja pesa demasiado para mí.",
                ),
                ("The street is very narrow.", "La calle es muy estrecha."),
                ("Is it safe to swim here?", "¿Es seguro nadar aquí?"),
                ("The glass is half empty.", "El vaso está medio vacío."),
                ("My clothes are still wet.", "Mi ropa sigue mojada."),
                ("We are almost there.", "Ya casi hemos llegado."),
                (
                    "It's too early to call.",
                    "Es demasiado temprano para llamar.",
                ),
                ("I hardly slept last night.", "Anoche apenas dormí."),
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
        "lecturas-2",
        "Lecturas intermedias",
        Intermediate,
        &[
            lesson(
                "r-maleta",
                "La maleta equivocada",
                "Una historia en pasado sobre una confusión.",
                &["by mistake", "turn out", "inside"],
                &["ingles/r_maleta.md"],
            )
            .lab("ingles-r-maleta")
            .phrases(&[
                (
                    "I was very nervous, so I didn't sleep on the plane.",
                    "Estaba muy nervioso, así que no dormí en el avión.",
                ),
                (
                    "I opened it, and I couldn't believe my eyes.",
                    "La abrí y no podía creer lo que veía.",
                ),
                ("It wasn't my suitcase.", "No era mi maleta."),
                (
                    "The interview was at nine the next morning.",
                    "La entrevista era a las nueve de la mañana siguiente.",
                ),
                (
                    "I had no suit, no shirt and no time.",
                    "No tenía traje, ni camisa, ni tiempo.",
                ),
                (
                    "The three interviewers laughed for a long time.",
                    "Los tres entrevistadores se rieron un buen rato.",
                ),
                ("\"I'm a clown,\" he said.", "Soy payaso —dijo."),
                ("I got the job.", "Conseguí el trabajo."),
                (
                    "They said I was good at solving problems.",
                    "Dijeron que se me daba bien resolver problemas.",
                ),
            ]),
            lesson(
                "r-cartas",
                "Cartas a nadie",
                "Una costumbre antigua y una respuesta inesperada.",
                &["used to", "while", "reply"],
                &["ingles/r_cartas.md"],
            )
            .lab("ingles-r-cartas")
            .phrases(&[
                (
                    "He put them in bottles and threw them into the sea.",
                    "Las metía en botellas y las tiraba al mar.",
                ),
                (
                    "\"Why do you do it?\" I asked him once.",
                    "¿Por qué lo haces? —le pregunté una vez.",
                ),
                (
                    "He died when I was sixteen.",
                    "Murió cuando yo tenía dieciséis años.",
                ),
                (
                    "He had an envelope from Iceland.",
                    "Traía un sobre de Islandia.",
                ),
                (
                    "My husband had just left, and I felt very alone.",
                    "Mi marido acababa de irse y me sentía muy sola.",
                ),
                (
                    "I read about your garden every winter.",
                    "Leo sobre tu jardín todos los inviernos.",
                ),
                (
                    "I hope it isn't too late.",
                    "Espero que no sea demasiado tarde.",
                ),
                (
                    "I sat down in his garden and wrote back.",
                    "Me senté en su jardín y le contesté.",
                ),
            ]),
            lesson(
                "r-dormir",
                "Por qué dormimos mal",
                "Un artículo corto con consejos.",
                &["should", "instead of", "at least"],
                &["ingles/r_dormir.md"],
            )
            .lab("ingles-r-dormir")
            .phrases(&[
                (
                    "Many adults don't sleep enough.",
                    "Muchos adultos no duermen lo suficiente.",
                ),
                (
                    "After a bad night we are slower and less patient.",
                    "Después de una mala noche somos más lentos y menos pacientes.",
                ),
                (
                    "The good news is that small changes can help.",
                    "La buena noticia es que los pequeños cambios pueden ayudar.",
                ),
                (
                    "Your body likes routine.",
                    "A tu cuerpo le gusta la rutina.",
                ),
                (
                    "Third, keep your bedroom dark, quiet and cool.",
                    "Tercero, mantén tu dormitorio oscuro, silencioso y fresco.",
                ),
                ("And what if you can't sleep?", "¿Y si no puedes dormir?"),
                (
                    "If the problem continues for weeks, talk to a doctor.",
                    "Si el problema dura semanas, habla con un médico.",
                ),
                (
                    "Finally, put your phone in another room.",
                    "Por último, deja el teléfono en otra habitación.",
                ),
            ]),
            lesson(
                "r-robot",
                "El robot que pedía perdón",
                "Un cuento de ciencia ficción con condicionales.",
                &["if + pasado", "as soon as", "be supposed to"],
                &["ingles/r_robot.md"],
            )
            .lab("ingles-r-robot")
            .phrases(&[
                (
                    "In our office there is a cleaning robot called Bob.",
                    "En nuestra oficina hay un robot de limpieza llamado Bob.",
                ),
                (
                    "Every time he hits a door, he says, \"I'm sorry.\"",
                    "Cada vez que choca con una puerta, dice: «Lo siento».",
                ),
                (
                    "He says it about forty times a night.",
                    "Lo dice unas cuarenta veces por noche.",
                ),
                (
                    "I had made a terrible mistake that day.",
                    "Ese día había cometido un error terrible.",
                ),
                (
                    "Bob hit the door next to my desk.",
                    "Bob chocó con la puerta que hay junto a mi mesa.",
                ),
                (
                    "If a machine could do it, I could do it too.",
                    "Si una máquina podía hacerlo, yo también.",
                ),
                (
                    "As soon as I got home, I called my friend.",
                    "En cuanto llegué a casa, llamé a mi amigo.",
                ),
                (
                    "The company wants to repair Bob next month.",
                    "La empresa quiere reparar a Bob el mes que viene.",
                ),
            ]),
            lesson(
                "r-idioma",
                "Aprender un idioma de mayor",
                "La experiencia de una estudiante de 71 años.",
                &["for / since", "give up", "make progress"],
                &["ingles/r_idioma.md"],
            )
            .lab("ingles-r-idioma")
            .phrases(&[
                (
                    "\"My grandson lives in Boston,\" she explains.",
                    "Mi nieto vive en Boston —explica—.",
                ),
                (
                    "I wanted to tell her stories.",
                    "Yo quería contarle cuentos.",
                ),
                ("At first it was difficult.", "Al principio fue difícil."),
                (
                    "She writes a sentence with each one and says it out loud.",
                    "Escribe una frase con cada una y la dice en voz alta.",
                ),
                (
                    "She still makes mistakes, but she doesn't mind.",
                    "Todavía comete errores, pero no le importa.",
                ),
                (
                    "\"Again!\" said the girl when it finished.",
                    "¡Otra vez! —dijo la niña cuando terminó.",
                ),
                (
                    "\"It was the best exam of my life,\" says Carmen.",
                    "Fue el mejor examen de mi vida —dice Carmen.",
                ),
            ]),
            lesson(
                "r-isla",
                "Un fin de semana sin internet",
                "Un diario breve de tres días.",
                &["be used to", "run out of", "realize"],
                &["ingles/r_isla.md"],
            )
            .lab("ingles-r-isla")
            .phrases(&[
                (
                    "Friday. We have arrived at the island.",
                    "Viernes. Hemos llegado a la isla.",
                ),
                (
                    "I told him that people used to live like this.",
                    "Le dije que antes la gente vivía así.",
                ),
                (
                    "\"How did they know the time?\" he asked.",
                    "¿Cómo sabían qué hora era? —preguntó.",
                ),
                (
                    "Saturday. It has rained all day.",
                    "Sábado. Ha llovido todo el día.",
                ),
                (
                    "Nobody could check who was right.",
                    "Nadie podía comprobar quién tenía razón.",
                ),
                ("My daughter told the best one.", "Mi hija contó la mejor."),
                (
                    "I didn't know she was so funny.",
                    "No sabía que era tan graciosa.",
                ),
                (
                    "Sunday. The sun came out at last.",
                    "Domingo. Por fin salió el sol.",
                ),
                (
                    "I realized that none of them was important.",
                    "Me di cuenta de que ninguno era importante.",
                ),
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
        "lecturas-3",
        "Lecturas avanzadas",
        Advanced,
        &[
            lesson(
                "r-puente",
                "El puente que nadie quería",
                "Un relato en voz pasiva y estilo indirecto.",
                &["be built", "claim", "had never + participio"],
                &["ingles/r_puente.md"],
            )
            .lab("ingles-r-puente")
            .phrases(&[
                (
                    "A famous poet said that it had ruined the river.",
                    "Un poeta famoso dijo que había estropeado el río.",
                ),
                (
                    "The mayor replied that he would think about it.",
                    "El alcalde respondió que lo pensaría.",
                ),
                (
                    "He thought about it for eleven years.",
                    "Lo pensó durante once años.",
                ),
                (
                    "Children were sent to a better school.",
                    "Se envió a los niños a una escuela mejor.",
                ),
                (
                    "In 1944 the bridge was damaged by a flood.",
                    "En 1944 una inundación dañó el puente.",
                ),
                (
                    "This time nobody suggested pulling it down.",
                    "Esta vez nadie propuso derribarlo.",
                ),
                (
                    "Among them was the old poet, carrying stones.",
                    "Entre ellos estaba el viejo poeta, cargando piedras.",
                ),
            ]),
            lesson(
                "r-decision",
                "Demasiadas opciones",
                "Un ensayo breve sobre decidir.",
                &["the more ..., the more ...", "whether", "regret"],
                &["ingles/r_decision.md"],
            )
            .lab("ingles-r-decision")
            .phrases(&[
                (
                    "Imagine a shop with thirty kinds of jam.",
                    "Imagina una tienda con treinta tipos de mermelada.",
                ),
                (
                    "It sounds wonderful, doesn't it?",
                    "Suena maravilloso, ¿verdad?",
                ),
                (
                    "We usually believe that more choice means more freedom.",
                    "Solemos creer que más opciones significan más libertad.",
                ),
                (
                    "Up to a point, that is true.",
                    "Hasta cierto punto, es verdad.",
                ),
                (
                    "The longer the list, the easier it is to regret.",
                    "Cuanto más larga es la lista, más fácil es arrepentirse.",
                ),
                ("So what can we do?", "Entonces, ¿qué podemos hacer?"),
                (
                    "Some decisions deserve weeks of thought.",
                    "Algunas decisiones merecen semanas de reflexión.",
                ),
                (
                    "Most of them are only jam.",
                    "La mayoría son solo mermelada.",
                ),
            ]),
            lesson(
                "r-codigo",
                "El fallo de las tres de la madrugada",
                "La historia de un error de programación.",
                &["should have + participio", "blame", "roll back"],
                &["ingles/r_codigo.md"],
            )
            .lab("ingles-r-codigo")
            .phrases(&[
                (
                    "At 3:07 a.m. my phone rang.",
                    "A las 3:07 de la madrugada sonó mi teléfono.",
                ),
                (
                    "\"The payments are down,\" said a voice.",
                    "Los pagos no funcionan —dijo una voz—.",
                ),
                (
                    "I had deployed a small change that evening.",
                    "Yo había desplegado un cambio pequeño aquella tarde.",
                ),
                (
                    "It was only one line, so I hadn't tested it.",
                    "Era solo una línea, así que no lo había probado.",
                ),
                (
                    "It had been down for nineteen minutes.",
                    "Había estado caída diecinueve minutos.",
                ),
                (
                    "The next morning my manager asked everybody to sit down.",
                    "A la mañana siguiente, mi jefa pidió a todos que se sentaran.",
                ),
                (
                    "Of course, I should have tested that line.",
                    "Por supuesto, debería haber probado esa línea.",
                ),
                (
                    "Now nobody can deploy without running the tests.",
                    "Ahora nadie puede desplegar sin ejecutar las pruebas.",
                ),
                ("And I sleep much better.", "Y yo duermo mucho mejor."),
            ]),
            lesson(
                "r-faro",
                "La última farera",
                "Un relato más largo, con descripciones y saltos en el tiempo.",
                &["no longer", "would", "as if"],
                &["ingles/r_faro.md"],
            )
            .lab("ingles-r-faro")
            .phrases(&[
                (
                    "Then one day a letter arrived.",
                    "Entonces, un día, llegó una carta.",
                ),
                (
                    "The lighthouse would be automatic from January.",
                    "El faro sería automático a partir de enero.",
                ),
                ("She was no longer needed.", "Ya no la necesitaban."),
                (
                    "Ingrid smiled and offered him some tea.",
                    "Ingrid sonrió y le ofreció té.",
                ),
                (
                    "In February there was a terrible storm.",
                    "En febrero hubo una tormenta terrible.",
                ),
                (
                    "A fishing boat was coming home with five people on board.",
                    "Un pesquero volvía a casa con cinco personas a bordo.",
                ),
                (
                    "It was small and yellow, and it was moving.",
                    "Era pequeña y amarilla, y se movía.",
                ),
                (
                    "They found her at the top, holding an oil lamp.",
                    "La encontraron arriba, sosteniendo una lámpara de aceite.",
                ),
                (
                    "\"How did you know we were there?\" asked the captain.",
                    "¿Cómo supo que estábamos allí? —preguntó el capitán.",
                ),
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
