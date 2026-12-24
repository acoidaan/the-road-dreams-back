use std::cell::Cell;

// the game is written in English, and this is what it says in Spanish.
// Two words that are the same in English but not here are told apart by their case

thread_local! {
    static CHOSEN: Cell<bool> = const { Cell::new(false) };
}

/// from now on, this thread speaks Spanish or not
pub fn choose(spanish: bool) {
    CHOSEN.set(spanish);
}

/// the same text in the language of the player
pub fn said(text: &str) -> &str {
    if CHOSEN.get() {
        in_spanish(text).unwrap_or(text)
    } else {
        text
    }
}

fn in_spanish(text: &str) -> Option<&'static str> {
    Some(match text {
        // the stop and the settings
        "CONTINUE" => "CONTINUAR",
        "NEW GAME" => "NUEVA PARTIDA",
        "OPTIONS" => "OPCIONES",
        "LANGUAGE" => "IDIOMA",
        "LEAVE" => "SALIR",
        "FORGET" => "¿OLVIDARLO",
        "EVERYTHING?" => "TODO?",
        "YES" => "SÍ",
        "LINE 23" => "LÍNEA 23",
        "VOLUME" => "VOLUMEN",
        "MOUSE" => "RATÓN",
        "MOUSE SPEED" => "SENSIBILIDAD",
        "MUSIC" => "MÚSICA",
        "EFFECTS" => "EFECTOS",
        "BRIGHTNESS" => "BRILLO",
        "INVERT MOUSE" => "INVERTIR RATÓN",
        "CONTROLS" => "CONTROLES",
        "SPEED TEST" => "RENDIMIENTO",
        "[E]  LESS THAN A MINUTE" => "[E]  MENOS DE UN MINUTO",
        // the speed test
        "CORES" => "NÚCLEOS",
        "PICTURES A SECOND" => "FPS DE MEDIA",
        "THE WORST 1 OF 100" => "FPS EN LO PEOR",
        "DRAWING, SHOWING" => "DIBUJAR, MOSTRAR",
        "[E]  GO BACK" => "[E]  VOLVER",
        "THE FIRST ROAD" => "LA PRIMERA CARRETERA",
        "THE SHOP" => "LA TIENDA",
        "THE WHEAT" => "EL TRIGO",
        "A FAST TURN" => "UN GIRO RÁPIDO",
        "THE MARSH" => "EL PANTANO",
        "THE GIANT" => "EL GIGANTE",
        "THE SNOW" => "LA NIEVE",
        "PLANTED CARS" => "COCHES PLANTADOS",
        "THE CAROUSEL" => "EL TIOVIVO",
        "THE TOLL" => "EL PEAJE",
        "THE FLOWERS" => "LAS FLORES",
        "THE ASH" => "LA CENIZA",
        "W S  CHOOSE   E  TAKE IT" => "W S  ELEGIR   E  ACEPTAR",
        "CALL HOME" => "LLAMA A CASA",
        "IT IS ME" => "SOY YO",
        "SETTINGS" => "AJUSTES",
        "[E]  WHAT YOU REMEMBER IS KEPT" => "[E]  SE GUARDA LO QUE RECUERDAS",
        "WALK, OR DRIVE" => "CAMINAR, O CONDUCIR",
        "LOOK AROUND" => "MIRAR",
        "RUN" => "CORRER",
        "SPACE" => "ESPACIO",
        "JUMP" => "SALTAR",
        "USE, GET IN, GET OUT" => "USAR, SUBIR, BAJAR",
        "SEE WHAT YOU HAVE" => "VER LO QUE TIENES",
        "ANSWER" => "RESPONDER",
        "FULL SCREEN" => "PANTALLA COMPLETA",
        "GO BACK" => "VOLVER",
        // what can be done
        "[TAB]  WHAT YOU REMEMBER" => "[TAB]  LO QUE RECUERDAS",
        "[E]  OPEN YOUR EYES" => "[E]  ABRE LOS OJOS",
        "WILL LIGHT" => "SE ENCENDERÁN",
        "WON'T" => "NO",
        "IT SOUNDS FULL" => "SUENA LLENA",
        "IT SOUNDS HOLLOW" => "SUENA HUECA",
        "SHAKE IT" => "AGITARLA",
        "HIS FACE" => "SU CARA",
        "YOUR FACE" => "TU CARA",
        "HE IS THINKING" => "ESTÁ PENSANDO",
        "IT LIGHTS" => "SE ENCIENDE",
        "NOTHING" => "NADA",
        "[E]  GET UP" => "[E]  LEVANTARTE",
        "[E]  POUR THE FUEL" => "[E]  ECHAR LA GASOLINA",
        "HOLD " => "MANTÉN ",
        "W  GO   S  BRAKE   A D  STEER" => "W  ACELERAR   S  FRENAR   A D  GIRAR",
        "[E]  GET OUT" => "[E]  BAJAR",
        "[E]  GET IN" => "[E]  SUBIR",
        "W A S D  WALK   SHIFT  RUN   ESC  SETTINGS" => {
            "W A S D  CAMINAR   SHIFT  CORRER   ESC  AJUSTES"
        }
        "OF" => "DE",
        "REMEMBERED" => "RECUERDOS",
        "DREAMED" => "SUEÑOS",
        "[E]  CLOSE YOUR EYES" => "[E]  CIERRA LOS OJOS",
        "LOOK BEHIND YOU" => "MIRA DETRÁS DE TI",
        "S  BRAKE" => "S  FRENA",
        "[E]  CHANGE THE STATION" => "[E]  CAMBIAR DE EMISORA",
        "[E]  PUT THE TAPE IN" => "[E]  PONER LA CINTA",
        "[E]  TURN THE TAPE OVER" => "[E]  DAR LA VUELTA A LA CINTA",
        "[E]  TAKE THE TAPE OUT" => "[E]  SACAR LA CINTA",
        "TAPE  A" => "CINTA A",
        "TAPE  B" => "CINTA B",
        // what you have
        "WHAT YOU HAVE" => "LO QUE TIENES",
        "CHOOSE" => "ELEGIR",
        "TURN IT" => "GIRARLO",
        "READ ON" => "SEGUIR",
        "CLOSE" => "CERRAR",
        "WHAT YOU REMEMBER" => "LO QUE RECUERDAS",
        "WHAT YOU HAVE SAID" => "LO QUE HAS DICHO",
        "THE TAPE" => "LA CINTA",
        "A COUNTER" => "UN MOSTRADOR",
        "THE CALL" => "LA LLAMADA",
        "IT IS RINGING" => "ESTÁ SONANDO",
        "THE PHOTOGRAPH" => "LA FOTO",
        "A ROOM FOR ONE" => "UNA HABITACIÓN PARA UNO",
        "THE RECEIPT" => "EL TICKET",
        "THE SAME COUNTER" => "EL MISMO MOSTRADOR",
        "YOUR NAME" => "TU NOMBRE",
        "HE HAS IT" => "LO TIENE ÉL",
        "THE DRAWING" => "EL DIBUJO",
        "HOME" => "CASA",
        "SCREWDRIVER" => "DESTORNILLADOR",
        "RADAR" => "RADAR",
        "FOG LAMPS" => "FAROS ANTINIEBLA",
        "THE FIRST GAS STATION" => "LA PRIMERA GASOLINERA",
        "A CAR AFTER THE TREE" => "UN COCHE DESPUÉS DEL ÁRBOL",
        "A CAR AFTER THE TOLL" => "UN COCHE DESPUÉS DEL PEAJE",
        // the counter of the car has four wheels, and it whispers
        "help" => "VEN!",
        "dad?" => "PAPA",
        "stop" => "PARA",
        "turn" => "GIRA",
        "back" => "HUYE",
        "not-" => "NO--",
        "here" => "AQUI",
        "wake" => "ABRE",
        // chapters
        "THERE HAS NEVER BEEN A BUS" => "NUNCA HA HABIDO BUS",
        "LAST GAS" => "ÚLTIMA GASOLINERA",
        "IT IS FOR YOU" => "ES PARA TI",
        "NO VACANCY" => "COMPLETO",
        "ONE FACE PER CAR" => "UNA CARA POR COCHE",
        "WE LEFT THE LIGHT ON" => "DEJAMOS LA LUZ ENCENDIDA",
        "SAG TSAL" => "ARENILOSAG AMITLÚ",
        "WAKE UP" => "DESPIERTA",
        // endings
        "AWAKE" => "DESPIERTAS",
        "THE NEXT ONE" => "EL SIGUIENTE",
        "THE CHAIR" => "LA SILLA",
        "THE FIELD" => "EL CAMPO",
        "BACKWARDS" => "MARCHA ATRÁS",
        "THE BED" => "LA CAMA",
        "THE RED CAR" => "EL COCHE ROJO",
        "LEFT BEHIND" => "TE QUEDAS ATRÁS",
        "THE COLD" => "EL FRÍO",
        "THE GARDEN" => "EL JARDÍN",
        "THE EMPTY SEAT" => "EL ASIENTO VACÍO",
        "THE WATER" => "EL AGUA",
        // signs
        "MISSING" => "SE BUSCA",
        "FOUND" => "ENCONTRADO",
        "YOU" => "TÚ",
        "SINCE" => "DESDE LAS",
        "THIS ONE" => "ESTE",
        "TOO" => "TAMBIÉN",
        "OPEN" => "ABIERTO",
        "NEPO" => "OTREIBA",
        "TOLL" => "PEAJE",
        "DO NOT" => "NO",
        "WAKE" => "DESPERTAR",
        "THE" => "AL",
        "DRIVER" => "CONDUCTOR",
        "OIL 4.12" => "GAS 4.12",
        "KNOCK" => "LLAMA",
        "COME BACK" => "VUELVE",
        "1 COFFEE" => "1 CAFÉ",
        "0 SLEEP" => "0 SUEÑO",
        "DRIVE SAFELY" => "BUEN VIAJE",
        "HOME  0" => "CASA  0",
        "HOME  412" => "CASA  412",
        "THE SEA" => "EL MAR",
        "NOT YET  7" => "AÚN NO  7",
        "YOU  3" => "TÚ  3",
        "BACK  -4" => "ATRÁS  -4",
        "HERE  1" => "AQUÍ  1",
        "23 HOME" => "23 CASA",
        "TIRED?" => "¿SUEÑO?",
        "REST AREA 5 KM" => "ÁREA DE DESCANSO 5 KM",
        "SOMEONE WAITS" => "ALGUIEN ESPERA",
        "KEEP DRIVING" => "SIGUE CONDUCIENDO",
        "HAVE YOU SEEN" => "¿HAS VISTO",
        "THIS ROAD" => "ESTA CARRETERA?",
        "YOU PASSED IT" => "YA LO HAS PASADO",
        "GO ON" => "SIGUE",
        "DO NOT WAKE" => "NO DESPERTAR",
        "THE DRIVER" => "AL CONDUCTOR",
        "WE MISS YOU" => "TE ECHAMOS DE MENOS",
        "IT DREAMS" => "TE DEVUELVE",
        "BACK" => "EL SUEÑO",
        "ANYWHERE" => "A DONDE SEA",
        "PLEASE" => "POR FAVOR",
        "OUT" => "FUERA",
        "NOT HERE" => "AQUÍ NO",
        // answers
        "TEN MORE MINUTES" => "DIEZ MINUTOS MÁS",
        "I CAN'T FIND THE BRAKE" => "NO ENCUENTRO EL FRENO",
        "ALMOST" => "CASI",
        "I DON'T KNOW WHERE WE ARE" => "NO SÉ DÓNDE ESTAMOS",
        "THERE IS NOBODY" => "NO HAY NADIE",
        "THEY STOPPED DRIVING" => "DEJARON DE CONDUCIR",
        "GO BACK TO SLEEP" => "VUELVE A DORMIR",
        "DON'T TELL ANYONE" => "NO SE LO DIGAS A NADIE",
        "I AM ONLY RESTING THEM" => "SOLO LES ESTOY DANDO UN RESPIRO",
        "WAKE ME UP" => "DESPIÉRTAME",
        // things that are sold
        "LITERS" => "LITROS",
        "ICE" => "HIELO",
        "DRINKS" => "BEBIDAS",
        "PHONE" => "TELÉFONO",
        // prompts
        "push the tree" => "empujar el árbol",
        "push the bed" => "empujar la cama",
        "knock" => "llamar",
        "lie down" => "tumbarte",
        "look at the can" => "mirar la lata",
        "try again" => "intentarlo otra vez",
        "look" => "mirar",
        "sit down" => "sentarte",
        "read" => "leer",
        "wake them up" => "despertar a quien duerme",
        "touch its face" => "tocarle la cara",
        "touch the floor" => "tocar el suelo",
        "smell it" => "olerlo",
        "use the pump" => "usar el surtidor",
        "take the can" => "coger la lata",
        "take the tape" => "coger la cinta",
        "take the receipt" => "coger el ticket",
        "look inside" => "mirar dentro",
        "take a coffee" => "coger un café",
        "take a snack" => "coger algo de comer",
        "ring the bell" => "tocar el timbre",
        "take the screwdriver" => "coger el destornillador",
        "read one" => "leer una",
        "listen" => "escuchar",
        "take the photograph" => "coger la foto",
        "open the door" => "abrir la puerta",
        "take the key" => "coger la llave",
        "take the drawing" => "coger el dibujo",
        "push it" => "empujarlo",
        "answer" => "contestar",
        "read the card" => "leer la tarjeta",
        "look at the driver" => "mirar a quien conduce",
        "touch it" => "tocarlo",
        "count the steps" => "contar los escalones",
        "open one" => "abrir una",
        "open it" => "abrirlo",
        "look at the water" => "mirar el agua",
        "watch" => "mirar las pantallas",
        "play something" => "tocar algo",
        "touch the clothes" => "tocar la ropa",
        "look through a window" => "mirar por una ventana",
                "hold the cradle" => "sujetar la cuna",
        "the mattress is warm." => "el colchón está caliente.",
        "you hold it. it waits until you look away." => {
            "la sujetas. espera a que dejes de mirar."
        }
        "touch the water" => "tocar el agua",
        "call it" => "llamarlo",
        "read them" => "leerlos",
        "stop it" => "pararlo",
        "look at the shoes" => "mirar los zapatos",
        "hold one" => "coger uno",
        "look at the bed" => "mirar la cama",
        "answer this one" => "contestar a este",
        "look through it" => "mirar a través",
        "count the horses" => "contar los caballos",
        "get on" => "subir",
        "look down" => "mirar abajo",
        "touch the ice" => "tocar el hielo",
        "pick it up" => "recogerlo",
        "shake it" => "agitarla",
        "knock on the glass" => "tocar en el cristal",
        "listen to it" => "escucharlo",
        "take the radar" => "coger el radar",
        "take the fog lamps" => "coger los faros antiniebla",
        "touch the screen" => "tocar la pantalla",
        // what stands in the road
        "they don't wake up." => "no se despierta.",
        "they turn over. you know that face." => "se da la vuelta. conoces esa cara.",
        "there is room for two." => "hay sitio para dos.",
        "it moves a little." => "se mueve un poco.",
        "the tree is still there. push it by hand." => {
            "el árbol sigue ahí. empújalo con las manos."
        }
        "it weighs nothing." => "no pesa nada.",
        "the bark is painted on." => "la corteza está pintada.",
        "one of the wheels cries." => "una de las ruedas llora.",
        "the bed is still there. push it by hand." => "la cama sigue ahí. empújala con las manos.",
        "the sheets are warm." => "las sábanas están calientes.",
        "that is your side of the bed." => "ese es tu lado de la cama.",
        "nobody answers. someone breathes." => "nadie contesta. alguien respira.",
        "the door is still there. knock." => "la puerta sigue ahí. llama.",
        "it was not locked." => "no estaba cerrada.",
        "it only wanted you to ask." => "solo quería que preguntaras.",
        // the trip
        "you don't know this place." => "no conoces este sitio.",
        "you had told someone ten more minutes." => "le habías dicho a alguien diez minutos más.",
        "there is a car. the engine is still warm." => "hay un coche. el motor sigue caliente.",
        "the line goes dead." => "se corta la línea.",
        "it was never connected." => "nunca estuvo conectado.",
        "the road is getting quiet." => "la carretera se está quedando callada.",
        "it is empty. it was always almost empty." => "está vacía. siempre estuvo casi vacía.",
        "it is enough. for now." => "es suficiente. por ahora.",
        "the needle goes up and stays there." => "la aguja sube y se queda ahí.",
        "it is not measuring fuel anymore." => "ya no está midiendo gasolina.",
        "the engine coughs and goes silent." => "el motor tose y se calla.",
        "there was a gas station. back there, in the dark." => {
            "había una gasolinera. ahí atrás, en lo oscuro."
        }
        "the tank is almost empty." => "el depósito está casi vacío.",
        "you close your eyes for a second." => "cierras los ojos un segundo.",
        "the road is under the wheels again." => "la carretera vuelve a estar bajo las ruedas.",
        "there is no road here." => "aquí no hay carretera.",
        "the grass looks the same in every direction." => {
            "la hierba es igual en todas direcciones."
        }
        "i should go back before i lose the lights." => "debería volver antes de perder las luces.",
        "the road gives up. this time." => "la carretera se rinde. por esta vez.",
        "the road gives up. you will not know what it was." => {
            "la carretera se rinde. no sabrás qué era."
        }
        "the phone is still ringing. it is for you." => "el teléfono sigue sonando. es para ti.",
        "nobody passes without sitting down with him." => "nadie pasa sin sentarse con él.",
        "have you not passed this place already?" => "¿no has pasado ya por aquí?",
        "again." => "otra vez.",
        "there is something here for you." => "aquí hay algo para ti.",
        "why don't you want to stop?" => "¿por qué no quieres parar?",
        "fuck. i should watch the road." => "joder. tengo que mirar la carretera.",
        "dad is going to kill me if i break his car." => "papá me mata como le rompa el coche.",
        "sorry. sorry. who am i talking to?" => "perdón. perdón. ¿con quién hablo?",
        "that one was already broken." => "ese ya estaba roto.",
        "ok. both hands on the wheel." => "vale. las dos manos en el volante.",
        "i didn't even see it." => "ni lo he visto.",
        "there goes the paint." => "adiós a la pintura.",
        "wake up. wake up. wake up." => "despierta. despierta. despierta.",
        "i shouldn't put the car in the water." => "no debería meter el coche en el agua.",
        "no no no. not the water. he just washed it." => {
            "no no no. en el agua no. que lo acaba de lavar."
        }
        "the water is warm. how do i know that?" => "el agua está caliente. ¿cómo lo sé?",
        "something under the car is holding the wheels." => {
            "algo debajo del coche sujeta las ruedas."
        }
        "no tone. only a road, far away." => "no hay tono. solo una carretera, a lo lejos.",
        "you dial your own number." => "marcas tu propio número.",
        "it is busy." => "comunica.",
        "you say hello." => "dices hola.",
        "you hear yourself say hello, a bit later." => "te oyes decir hola, un poco más tarde.",
        "it doesn't let you. it has already told you everything." => {
            "no te deja. ya te lo ha dicho todo."
        }
        "an old can. it weighs nothing." => "una lata vieja. no pesa nada.",
        "the can is full. the car is not." => "la lata está llena. el coche no.",
        "the pump is dry. it was only for you." => "el surtidor está seco. era solo para ti.",
        "i need something to put it in." => "necesito algo donde echarla.",
        "there was a can on the ground, next to the pumps." => {
            "había una lata en el suelo, junto a los surtidores."
        }
        "the numbers go up. they are not liters." => "los números suben. no son litros.",
        "it is out of tune." => "está desafinado.",
        "your fingers know this song." => "tus dedos conocen esta canción.",
        "you never learned to play." => "nunca aprendiste a tocar.",
        "the last note keeps sounding." => "la última nota sigue sonando.",
        "nobody comes." => "no viene nadie.",
        "hello?" => "¿hola?",
        "another bell answers. it is behind that wall." => {
            "otro timbre contesta. está detrás de esa pared."
        }
        "there is nothing behind that wall." => "detrás de esa pared no hay nada.",
        "better not to insist." => "mejor no insistir.",
        "'a match that lights shows a face.'" => "'una cerilla que se enciende enseña una cara.'",
        "'a face that is shown loses a candle.'" => "'una cara enseñada pierde una vela.'",
        "'if yours doesn't light, strike again.'" => "'si la tuya no se enciende, repites.'",
        "he has your face. he has had it for a while." => {
            "tiene tu cara. la tiene desde hace tiempo."
        }
        "'you took your time', you say. his mouth moves too." => {
            "'has tardado', dices. su boca también se mueve."
        }
        "'two faces', he says, looking at your car. 'the sign says one.'" => {
            "'dos caras', dice mirando tu coche. 'el cartel dice una.'"
        }
        "you look back. there is nobody in the car." => "miras atrás. no hay nadie en el coche.",
        // alone
        "i shouldn't get out here..." => "no debería bajarme aquí...",
        "no. not with all of them there." => "no. con todos esos ahí, no.",
        "the door stays closed." => "la puerta se queda cerrada.",
        "they are not looking at me. they are looking at the car." => {
            "no me miran a mí. miran el coche."
        }
        "i shouldn't go near them..." => "no debería acercarme...",
        "my legs know better than me." => "mis piernas saben más que yo.",
        "they have not moved. i have." => "ellos no se han movido. yo sí.",
        "they are standing in the water. all of them." => "están de pie en el agua. todos.",
        "one of them has heard the engine." => "uno de ellos ha oído el motor.",
        "the water is up to their waist." => "el agua les llega a la cintura.",
        "i am not getting out with that there." => "yo no me bajo con eso ahí.",
        "no. no. no. keep driving." => "no. no. no. sigue conduciendo.",
        "if i don't open the door it hasn't seen me." => "si no abro la puerta, no me ha visto.",
        "my hand doesn't want to open the door." => "mi mano no quiere abrir la puerta.",
        "that is close enough." => "ya está bastante cerca.",
        "it has turned its head. it has turned its head." => {
            "ha girado la cabeza. ha girado la cabeza."
        }
        "back. slowly. back to the car." => "atrás. despacio. de vuelta al coche.",
        "it gets too deep. something touches my leg." => {
            "se hace muy hondo. algo me toca la pierna."
        }
        "whoever lives there doesn't want visits." => "quien vive ahí no quiere visitas.",
        "the light goes further when i get close." => "la luz se aleja cuando me acerco.",
        "the water reaches the door. not here." => "el agua llega a la puerta. aquí no.",
        "if i open it, everything gets wet. he would know." => {
            "si la abro se moja todo. se daría cuenta."
        }
        "the wheels don't touch the ground anymore." => "las ruedas ya no tocan el suelo.",
        "you are next to the car. you never left it." => {
            "estás al lado del coche. nunca te has ido."
        }
        "i should take the car." => "debería coger el coche.",
        "it is too far to walk. it is always too far." => {
            "está muy lejos para ir a pie. siempre está muy lejos."
        }
        "i left the car alone. i should go back." => "he dejado el coche solo. debería volver.",
        "nobody walks on this road. nobody." => "nadie camina por esta carretera. nadie.",
        "dad always said: never leave the car." => "papá siempre decía: nunca dejes el coche.",
        "did i leave the engine running?" => "¿he dejado el motor en marcha?",
        "the road gets longer when i walk." => "la carretera se alarga cuando camino.",
        "my feet hurt. how long have i been walking?" => {
            "me duelen los pies. ¿cuánto llevo caminando?"
        }
        "not without the car." => "sin el coche no.",
        "i have to open it. i need the car on this side." => {
            "tengo que abrirlo. necesito el coche a este lado."
        }
        "if i leave the car here somebody will take it." => {
            "si dejo el coche aquí, alguien se lo llevará."
        }
        "i can't see the bottom." => "no veo el fondo.",
        "the water is black. i am not going in there." => "el agua está negra. yo ahí no entro.",
        "something moves the water from below." => "algo mueve el agua desde abajo.",
        "it is not that deep. that is what it wants me to think." => {
            "no es tan hondo. eso quiere que piense."
        }
        "those are not my steps." => "esos no son mis pasos.",
        "it was further away." => "estaba más lejos.",
        "don't blink. don't blink." => "no parpadees. no parpadees.",
        "they only move when i look at something else." => "solo se mueven cuando miro otra cosa.",
        "was that the door of the car?" => "¿esa ha sido la puerta del coche?",
        "there was someone at the door of my car." => "había alguien en la puerta de mi coche.",
        "they want to leave as much as i do." => "tiene tantas ganas de irse como yo.",
        "that is the engine of my car." => "ese es el motor de mi coche.",
        "hey. hey! wait!" => "eh. ¡eh! ¡espera!",
        "someone sits down behind you." => "alguien se sienta detrás de ti.",
        // the radio
        "the radio turns on. nobody has touched it." => "la radio se enciende. nadie la ha tocado.",
        "'it is 4:02. a grey car has left the road at 4:12.'" => {
            "'son las 4:02. un coche gris se ha salido a las 4:12.'"
        }
        "'the driver was alone', says the radio." => "'conducía sin compañía', dice la radio.",
        "'that is what the driver says.'" => "'eso es lo que dice quien conducía.'",
        "'if you are in a grey car, don't close your eyes.'" => {
            "'si vas en un coche gris, no cierres los ojos.'"
        }
        "'there are ten minutes left.'" => "'quedan diez minutos.'",
        "'it is 4:11. we know who is driving.'" => "'son las 4:11. sabemos quién conduce.'",
        "'at the last tree. touch their shoulder.'" => "'en el último árbol. tócale el hombro.'",
        "'it is 4:02. nobody has left the road tonight.'" => {
            "'son las 4:02. nadie se ha salido esta noche.'"
        }
        "'nobody yet.'" => "'nadie todavía.'",
        "'it is 4:02. a red car has left the road at 4:12.'" => {
            "'son las 4:02. un coche rojo se ha salido a las 4:12.'"
        }
        "'somebody was standing in the way.'" => "'había alguien de pie en medio.'",
        "'it is 4:02. a black car has passed the toll.'" => {
            "'son las 4:02. un coche negro ha pasado el peaje.'"
        }
        "'the driver was wearing the coat of another one.'" => {
            "'quien conducía llevaba el abrigo de otro.'"
        }
        "'it is 4:02. they have found a car with the doors open.'" => {
            "'son las 4:02. han encontrado un coche abierto.'"
        }
        "'there was straw on the pedals.'" => "'había paja en los pedales.'",
        "'it is 4:02. somebody has woken up on a bench.'" => {
            "'son las 4:02. alguien se ha despertado en un banco.'"
        }
        "'they are asking who was driving, then.'" => "'pregunta quién conducía, entonces.'",
        "'it is 4:02. there is a bed in the road.'" => {
            "'son las 4:02. hay una cama en la carretera.'"
        }
        "'drive slowly. it is not empty.'" => "'conduzca despacio. no está vacía.'",
        "'it is 4:02. two cars have hit the same tree.'" => {
            "'son las 4:02. dos coches han dado con el mismo árbol.'"
        }
        "'it was the same car both times.'" => "'las dos veces era el mismo coche.'",
        "'it is 4:02. a car has been stolen.'" => "'son las 4:02. han robado un coche.'",
        "'you know where it is. you are driving it.'" => "'ya sabes dónde está. lo conduces tú.'",
        "'it is 4:02. there is snow on the road.'" => "'son las 4:02. hay nieve en la carretera.'",
        "'somebody has given a scarf to every one of them.'" => {
            "'alguien les ha puesto una bufanda a todos.'"
        }
        "'it is 4:02. they have found a car under the flowers.'" => {
            "'son las 4:02. hay un coche debajo de las flores.'"
        }
        "'the engine was still warm.'" => "'el motor seguía caliente.'",
        "'it is 4:02. they are looking for a small shoe.'" => {
            "'son las 4:02. buscan un zapato pequeño.'"
        }
        "'if you find it, tell the truth this time.'" => {
            "'si lo encuentras, esta vez di la verdad.'"
        }
        "'it is 4:02. a car has stopped at a pier.'" => {
            "'son las 4:02. un coche ha parado en un muelle.'"
        }
        "'the driver was dry. the seat was not.'" => "'la ropa estaba seca. el asiento no.'",
        "'a correction', says the radio. 'the driver was tired.'" => {
            "'una corrección', dice la radio. 'conducía con sueño.'"
        }
        "'somebody knew it. they had recorded a tape.'" => {
            "'alguien lo sabía. había grabado una cinta.'"
        }
        "'a correction. somebody was on the phone with the car.'" => {
            "'una corrección. alguien hablaba por teléfono con el coche.'"
        }
        "'they have heard everything.'" => "'lo ha oído todo.'",
        "'a correction. there were two people in the car.'" => {
            "'una corrección. en el coche iban dos personas.'"
        }
        "'we have only found one.'" => "'solo hemos encontrado a una.'",
        "'a correction. the driver had stopped at 4:02.'" => {
            "'una corrección. el coche había parado a las 4:02.'"
        }
        "'ten minutes. they could have slept there.'" => {
            "'diez minutos. podía haber dormido allí.'"
        }
        "'we have the name of the driver.'" => "'tenemos el nombre de quien conducía.'",
        "it is yours. the radio says it like someone who knows you." => {
            "es el tuyo. la radio lo dice como si te conociera."
        }
        "'a correction. they were almost home.'" => "'una corrección. casi habían llegado a casa.'",
        "'from the tree you can see a yellow window.'" => {
            "'desde el árbol se ve una ventana amarilla.'"
        }
        "you have dreamed everything. the road has not." => {
            "tú ya lo has soñado todo. la carretera no."
        }
        "six things to remember. then, the driver." => {
            "seis cosas que recordar. luego, quien conduce."
        }
        "at the last tree there is a driver. go and look." => {
            "en el último árbol hay alguien al volante. ve a mirar."
        }
        "the man of the toll never loses. what if you do?" => {
            "el hombre del peaje nunca pierde. ¿y si pierdes tú?"
        }
        "the road can't follow you into the grass." => {
            "la carretera no puede seguirte por la hierba."
        }
        "the road also goes the other way." => "la carretera también va hacia el otro lado.",
        "there is a bed in the road. it is made." => "hay una cama en la carretera. está hecha.",
        "the next car is red. don't stop to remember." => {
            "el próximo coche es rojo. no te pares a recordar."
        }
        "a car that is left alone doesn't stay alone." => {
            "un coche que se queda solo no se queda solo."
        }
        "the snow only asks you to stand still." => "la nieve solo te pide que te quedes quieto.",
        "it smells sweet at the end. close your eyes." => "al final huele dulce. cierra los ojos.",
        "someone small asks you things. lie to them." => {
            "alguien pequeño te pregunta cosas. miéntele."
        }
        "at the end of a pier, someone waves. wave back." => {
            "al final de un muelle, alguien saluda. saluda tú."
        }
        // awake
        "you touch your own shoulder." => "te tocas tu propio hombro.",
        "a horn. gravel. a white line under the wheel." => {
            "un claxon. gravilla. una línea blanca bajo la rueda."
        }
        "keep your eyes open." => "mantén los ojos abiertos.",
        "'wake up!'" => "'¡despierta!'",
        "the trees are only trees." => "los árboles solo son árboles.",
        "'i am still here', says the phone on the seat." => {
            "'sigo aquí', dice el teléfono en el asiento."
        }
        "the phone rings on the seat. you can't let go of the wheel." => {
            "suena el teléfono en el asiento. no puedes soltar el volante."
        }
        "'i can see our light.'" => "'veo nuestra luz.'",
        "'are we there yet?'" => "'¿hemos llegado ya?'",
        "'don't look at them. look at the line.'" => "'no los mires. mira la línea.'",
        "there is nobody by the road. only when you blink." => {
            "no hay nadie en el arcén. solo cuando parpadeas."
        }
        "'don't tell him your name this time.'" => "'esta vez no le digas tu nombre.'",
        "'you are talking in your sleep.'" => "'estás hablando en sueños.'",
        "'wake up. wake up. wake up.'" => "'despierta. despierta. despierta.'",
        "'your eyes are closed.'" => "'tienes los ojos cerrados.'",
        "there is someone in the road." => "hay alguien en la carretera.",
        "there is nobody in the road." => "no hay nadie en la carretera.",
        "it is very quiet without the engine." => "hay mucho silencio sin el motor.",
        "someone is breathing behind you." => "alguien respira detrás de ti.",
        "it is 4:12." => "son las 4:12.",
        "they were there the whole night." => "ha estado ahí toda la noche.",
        "'are we home?'" => "'¿estamos en casa?'",
        "you say that you don't know. that you are going to stop here." => {
            "dices que no lo sabes. que vas a parar aquí."
        }
        "'okay', and they go back to sleep." => "'vale', y se vuelve a dormir.",
        "asleep, with the red car in their hands." => "duerme, con el coche rojo en las manos.",
        "you don't say ten more minutes. you don't say anything." => {
            "no dices diez minutos más. no dices nada."
        }
        // what you carry
        "it is screwed in. my nails are not enough." => "está atornillado. con las uñas no puedo.",
        "i need a screwdriver." => "necesito un destornillador.",
        "a screwdriver. the handle is warm." => "un destornillador. el mango está caliente.",
        "it could take something out of another car." => "podría sacarle algo a otro coche.",
        "press tab to see what is in your pockets." => {
            "pulsa tab para ver lo que llevas en los bolsillos."
        }
        "four screws. somebody had already loosened three." => {
            "cuatro tornillos. alguien ya había aflojado tres."
        }
        "it is still on. there is a dot in the middle." => {
            "sigue encendido. hay un punto en el medio."
        }
        "they come out easily." => "salen con facilidad.",
        "they were still looking for someone." => "seguían buscando a alguien.",
        "there were four holes on the dashboard. it fits." => {
            "había cuatro agujeros en el salpicadero. encaja."
        }
        "every dot is something. it doesn't say what." => "cada punto es algo. no dice qué.",
        "now you can see further." => "ahora ves más lejos.",
        "now you are seen from further." => "ahora te ven desde más lejos.",
        // the tape
        "'are you listening? this is so you don't fall asleep.'" => {
            "'¿me oyes? esto es para que no te duermas.'"
        }
        "'count the posts. tell me how many are missing.'" => {
            "'cuenta los postes. dime cuántos faltan.'"
        }
        "'sing with me. you never know the words.'" => "'canta conmigo. nunca te sabes la letra.'",
        "'the little one is asleep. don't take the curves so fast.'" => {
            "'peque duerme. no cojas las curvas tan rápido.'"
        }
        "'we left the light on. we always leave the light on.'" => {
            "'dejamos la luz encendida. siempre la dejamos encendida.'"
        }
        "'this side is empty. why are you listening?'" => {
            "'este lado está vacío. ¿por qué escuchas?'"
        }
        "'if someone is standing by the road, it is not me.'" => {
            "'si hay alguien de pie en el arcén, no soy yo.'"
        }
        "'i recorded this tomorrow.'" => "'esto lo grabé mañana.'",
        "'don't let the little one talk to them.'" => "'no dejes que peque hable con ellos.'",
        "'you can open your eyes now.'" => "'ya puedes abrir los ojos.'",
        "every station is at 4.12." => "todas las emisoras están en el 4.12.",
        "someone is reading a list of names." => "alguien lee una lista de nombres.",
        "someone is breathing." => "alguien respira.",
        "it is the weather. it says it is going to be night." => {
            "es el tiempo. dice que va a ser de noche."
        }
        "they say the road is closed. they don't say where." => {
            "dicen que la carretera está cortada. no dicen dónde."
        }
        "your name is not on the list. not yet." => "tu nombre no está en la lista. todavía no.",
        "that is not a distance." => "eso no es una distancia.",
        "the numbers are spelling something." => "los números están escribiendo algo.",
        "dad said the counter was fine." => "papá dijo que el contador iba bien.",
        "i haven't driven that much. nobody has." => {
            "no he conducido tanto. nadie ha conducido tanto."
        }
        // moments
        "a bit more. i can do it." => "un poco más. yo puedo.",
        "almost. almost." => "casi. casi.",
        "the last candle." => "la última vela.",
        "he stands up. you find out that you can't." => "se levanta. descubres que tú no puedes.",
        "your coat fits him." => "tu abrigo le queda bien.",
        "he knows how to drive it." => "sabe conducirlo.",
        "a door closes. not yours." => "se cierra una puerta. no es la tuya.",
        "it smells sweet. your eyes close on their own." => {
            "huele dulce. los ojos se te cierran solos."
        }
        "the flowers are closer to the road." => "las flores están más cerca de la carretera.",
        "all of them have turned around to look at you." => "todas se han girado para mirarte.",
        "there is one on the seat next to you." => "hay una en el asiento de al lado.",
        "you are down there, looking up." => "estás ahí abajo, mirando hacia arriba.",
        "you wave first." => "saludas tú primero.",
        "you are not waving anymore." => "ya no saludas.",
        "you are holding out a hand. it almost reaches the boards." => {
            "tiendes una mano. casi llega a las tablas."
        }
        "if i look again, i will take it." => "si vuelvo a mirar, la cogeré.",
        "i can't feel my feet. i should move." => "no siento los pies. debería moverme.",
        "if i don't move, it doesn't hurt." => "si no me muevo, no duele.",
        "just a bit more. it is almost warm." => "solo un poco más. casi da calor.",
        "'you are lying.'" => "'estás mintiendo.'",
        "'next time i won't believe you.'" => "'la próxima vez no te creeré.'",
        "there is someone on the back seat." => "hay alguien en el asiento de atrás.",
        "they talk in their sleep." => "habla en sueños.",
        "there is nobody. the seat belt is fastened." => {
            "no hay nadie. el cinturón está abrochado."
        }
        "a toy car on the seat. it is still warm." => {
            "un coche de juguete en el asiento. sigue caliente."
        }
        "the mirror says something else." => "el espejo dice otra cosa.",
        "there is another number 4." => "hay otro número 4.",
        "someone knocks back, slower." => "alguien contesta a los golpes, más despacio.",
        "something comes out from under the door." => "algo sale por debajo de la puerta.",
        "nobody answers now." => "ahora no contesta nadie.",
        "you gave them your turn." => "le has dado tu turno.",
        "a key with a number 4." => "una llave con un número 4.",
        "it is warm. someone was holding it." => "está caliente. alguien la tenía en la mano.",
        "it doesn't move. something small is leaning on it." => {
            "no se mueve. algo pequeño se apoya en ella."
        }
        "the bed is made for one." => "la cama está hecha para uno.",
        "it is locked. this is my room. i know it is my room." => {
            "está cerrada. es mi habitación. sé que es mi habitación."
        }
        "there is another number 4 further along." => "hay otro número 4 más adelante.",
        "the door." => "la puerta.",
        "three knocks. very low, close to the floor." => "tres golpes. muy abajo, cerca del suelo.",
        "'is it you?'" => "'¿eres tú?'",
        "'i can't sleep in there.'" => "'ahí dentro no puedo dormir.'",
        "'can we go home?'" => "'¿nos vamos a casa?'",
        "there is nobody outside." => "no hay nadie fuera.",
        // places
        "you wait for the bus." => "esperas el bus.",
        "there has never been a bus. there is only a bench." => {
            "nunca ha habido bus. solo hay un banco."
        }
        "the photo is from tomorrow." => "la foto es de mañana.",
        "you are in a bed. you look well." => "estás en una cama. tienes buena cara.",
        "line 23. last stop." => "línea 23. última parada.",
        "someone scratched out where it goes." => "alguien ha rayado a dónde va.",
        "it is not cold here." => "aquí no hace frío.",
        "it doesn't melt. it is sweating." => "no se derrite. está sudando.",
        "a toy car. it is parked very carefully." => {
            "un coche de juguete. está aparcado con mucho cuidado."
        }
        "someone small has waited here. they got tired." => {
            "alguien pequeño ha esperado aquí. se cansó."
        }
        "it is wet, but it hasn't rained." => "está mojado, pero no ha llovido.",
        "the steps come from the road. they only come." => {
            "las pisadas vienen de la carretera. solo vienen."
        }
        "it has grown where you were lying." => "ha crecido donde estabas tú.",
        "it is still warm." => "sigue caliente.",
        "they have your shoes on." => "lleva puestos tus zapatos.",
        "they breathe out when you breathe in." => "suelta el aire cuando tú lo coges.",
        "the bench is still warm." => "el banco sigue caliente.",
        "it is your car." => "es tu coche.",
        "the engine is cold. it has been here for years." => "el motor está frío. lleva años aquí.",
        "better not." => "mejor no.",
        "it is fresh. there is nobody here to make it." => {
            "está recién hecho. no hay nadie que lo haga."
        }
        "the last one is still in your lap." => "el último sigue en tu regazo.",
        "everything here is from the island." => "todo lo de aquí es de la isla.",
        "you have never told anyone about the island." => {
            "nunca le has hablado a nadie de la isla."
        }
        "it tastes like the beach." => "sabe a playa.",
        "the bag was already empty." => "la bolsa ya estaba vacía.",
        "every face has the eyes cut out." => "todas las caras tienen los ojos recortados.",
        "the date is next week." => "la fecha es de la semana que viene.",
        "from here the car can be seen." => "desde aquí se ve el coche.",
        "someone has sat here every night to look at it." => {
            "alguien se ha sentado aquí cada noche a mirarlo."
        }
        "a television, turned low." => "una televisión, muy baja.",
        "it is describing this parking lot." => "está describiendo este aparcamiento.",
        "you watch the bed for a while." => "miras la cama un rato.",
        "the shape under the blanket breathes with you." => {
            "lo que hay bajo la manta respira contigo."
        }
        "it is your place at the table." => "es tu sitio en la mesa.",
        "the plate is still warm." => "el plato sigue caliente.",
        "there is a chair on the wall." => "hay una silla en la pared.",
        "from there, this would be the floor." => "desde ahí, esto sería el suelo.",
        "it takes a long time to come back." => "tarda mucho en volver.",
        "'drive carefully'." => "'conduce con cuidado'.",
        "it is your handwriting." => "es tu letra.",
        // what is around the road
        "you wait. everyone here is waiting." => "esperas. aquí todo el mundo espera.",
        "you don't remember what for." => "no recuerdas a qué.",
        "it is your size. you are not." => "es de tu talla. tú no.",
        "one less than when you started counting." => "uno menos que cuando empezaste a contar.",
        "a letter for you. it is only the envelope." => "una carta para ti. solo es el sobre.",
        "it was sent tomorrow." => "la enviaron mañana.",
        "all the bottles are full of the same water." => {
            "todas las botellas están llenas de la misma agua."
        }
        "it tastes like rain." => "sabe a lluvia.",
        "it is dry inside." => "por dentro está seco.",
        "someone has left the radio on. it is your song." => {
            "alguien ha dejado la radio puesta. es tu canción."
        }
        "the same road in all of them." => "la misma carretera en todas.",
        "in one of them the car is empty." => "en una de ellas el coche está vacío.",
        "all of them are your size." => "todas son de tu talla.",
        "they are wet, and it hasn't rained." => "están mojadas, y no ha llovido.",
        "the dress is not yours. the dress is new." => {
            "el vestido no es tuyo. el vestido es nuevo."
        }
        "there are four plates. this one is yours." => "hay cuatro platos. este es el tuyo.",
        "nobody starts to eat." => "nadie empieza a comer.",
        "there is a table, and a lamp, and someone very small." => {
            "hay una mesa, y una lámpara, y alguien muy pequeño."
        }
        "they are looking through the window at something smaller." => {
            "mira por la ventana algo más pequeño."
        }
        "the seat belt is fastened. there is nobody in it." => {
            "el cinturón está abrochado. no hay nadie dentro."
        }
        "the counter says 0412." => "el contador dice 0412.",
        "it is warm." => "está caliente.",
        "someone has just got out. there are no steps." => {
            "alguien acaba de salir. no hay pisadas."
        }
        "you hear it come up. it comes from very far down." => "lo oyes subir. viene de muy abajo.",
        "it stops here. something inside is out of breath." => {
            "para aquí. algo dentro está sin aliento."
        }
        "the doors don't open." => "las puertas no se abren.",
        "all of them point to different places." => "todos señalan sitios distintos.",
        "all of them are the place where you are standing." => "todos son el sitio donde estás.",
        "you hold the chain until it is still." => "sujetas la cadena hasta que se queda quieto.",
        "when you let it go it starts again. higher." => "al soltarla vuelve a empezar. más alto.",
        "nine pairs, very tidy, looking at the road." => {
            "nueve pares, muy ordenados, mirando a la carretera."
        }
        "you look at your feet. just in case." => "te miras los pies. por si acaso.",
        "they don't tick. they breathe in at the same time." => {
            "no hacen tictac. cogen aire a la vez."
        }
        "there is already a hand on it." => "ya hay una mano en él.",
        "you let it go." => "lo sueltas.",
        "it is warm. it breathes once every minute." => {
            "está caliente. respira una vez por minuto."
        }
        "the sea is 412 kilometers from here." => "el mar está a 412 kilómetros de aquí.",
        "it was looking for it too." => "también lo estaba buscando.",
        "there is a card with your name on it." => "hay una tarjeta con tu nombre.",
        "'he hasn't woken up yet. talk to him.'" => "'aún no ha despertado. háblale.'",
        "'can you pass the phone to the one next to you?'" => "'¿me pasas a quien tienes al lado?'",
        "you look. there is nobody next to you." => "miras. no tienes a nadie al lado.",
        "'thank you', says the voice." => "'gracias', dice la voz.",
        "it is morning there. someone is hanging out the clothes." => {
            "allí es por la mañana. alguien tiende la ropa."
        }
        "they wave at you to come in." => "te hace señas para que entres.",
        "it doesn't open from this side." => "no se abre desde este lado.",
        "seven. there is a place for eight." => "siete. hay sitio para ocho.",
        "the eighth has been walking next to the car for a while." => {
            "el octavo lleva un rato caminando junto al coche."
        }
        "'not today', says the driver. 'you came by car.'" => {
            "'hoy no', dice quien conduce. 'has venido en coche.'"
        }
        "all of them have a ticket with your name." => "todos llevan un billete con tu nombre.",
        "there is a light at the bottom, and a road." => "al fondo hay una luz, y una carretera.",
        "a car goes by, very small. it is yours." => "pasa un coche, muy pequeño. es el tuyo.",
        "paper and wire. the paint is wet." => "papel y alambre. la pintura está fresca.",
        "then what is that one up there?" => "¿entonces qué es esa de ahí arriba?",
        "one of the feet is still looking for the brake." => {
            "uno de los pies sigue buscando el freno."
        }
        "a red car, as long as a finger." => "un coche rojo, largo como un dedo.",
        "the steps are small. they come from the road and stop here." => {
            "las pisadas son pequeñas. vienen de la carretera y acaban aquí."
        }
        "you leave it where it was. someone will come back for it." => {
            "lo dejas donde estaba. alguien volverá a buscarlo."
        }
        "it starts to snow inside." => "dentro empieza a nevar.",
        "someone wakes up in the shelter and looks at you." => {
            "alguien se despierta en la parada y te mira."
        }
        "here it also snows a bit more." => "aquí también nieva un poco más.",
        "'close the door. they catch cold.'" => "'cierra la puerta. cogen frío.'",
        "there is no door." => "no hay puerta.",
        "there are roots around the wheel. the engine is warm." => {
            "hay raíces en el volante. el motor está caliente."
        }
        "you parked it here a moment ago." => "lo aparcaste aquí hace un momento.",
        "it breathes when you breathe." => "respira cuando tú respiras.",
        "you hold your breath. it doesn't." => "aguantas la respiración. él no.",
        "the seat is still warm." => "el asiento sigue caliente.",
        "the counter stopped at 1365." => "el contador se paró en 1365.",
        "there is a map. every road on it is this one." => {
            "hay un mapa. todas sus carreteras son esta."
        }
        "it is snoring." => "está roncando.",
        "you breathe at the same time." => "respiráis a la vez.",
        "the noise makes a shape." => "el ruido forma una figura.",
        "it is a road at night." => "es una carretera de noche.",
        "it is you, seen from behind." => "eres tú, de espaldas.",
        "it was never plugged in." => "nunca estuvo enchufada.",
        // how each dream ends
        "you call home and say where you are." => "llamas a casa y dices dónde estás.",
        "someone is coming for you. it is not far." => "vienen a buscarte. no está lejos.",
        "there was coffee in your lap. it is cold." => "tenías café en el regazo. está frío.",
        "you close your eyes. the car is not moving." => "cierras los ojos. el coche no se mueve.",
        "the radio says that nobody has left the road tonight." => {
            "la radio dice que nadie se ha salido esta noche."
        }
        "nobody is standing by the road." => "no hay nadie de pie en el arcén.",
        "the driver has a face you should know." => {
            "quien conduce tiene una cara que deberías conocer."
        }
        "you wait for it to come to you." => "esperas a que te venga.",
        "you wait next to the road, so you can see who comes." => {
            "esperas junto a la carretera, para ver quién viene."
        }
        "there are headlights far away." => "hay unos faros a lo lejos.",
        "when they get close you will not be here." => "cuando se acerquen ya no estarás aquí.",
        "it is not a bad chair." => "no es una mala silla.",
        "someone will come. they always need to pass." => {
            "alguien vendrá. siempre necesitan pasar."
        }
        "learn to count the matches." => "aprende a contar las cerillas.",
        "you can't hear the road anymore." => "ya no oyes la carretera.",
        "after a while it can't hear you." => "al rato ella tampoco te oye a ti.",
        "the grass is warm, like something asleep." => "la hierba está tibia, como algo dormido.",
        "you lie down to listen to it breathe." => "te tumbas para oírla respirar.",
        "you shake them by the shoulder." => "le sacudes el hombro.",
        "they open your eyes." => "abre tus ojos.",
        "'i was having a dream', you say." => "'estaba soñando', dices.",
        "'i was driving.'" => "'estaba conduciendo.'",
        "it is your side of the bed." => "es tu lado de la cama.",
        "someone turns off the lamp for you." => "alguien te apaga la lámpara.",
        "you can hear cars, going around you, very slowly." => {
            "oyes coches, que te esquivan muy despacio."
        }
        "you dream of a road." => "sueñas con una carretera.",
        "there was someone in the road." => "había alguien en la carretera.",
        "you had seen that face in the mirror." => "habías visto esa cara en el espejo.",
        "you turn the wheel. there is only one tree." => "giras el volante. solo hay un árbol.",
        "two red lights, and then only the road." => "dos luces rojas, y luego solo la carretera.",
        "they didn't look back. you wouldn't either." => {
            "no ha mirado atrás. tú tampoco lo harías."
        }
        "there are others here. they have been waiting for years." => {
            "aquí hay más gente. llevan años esperando."
        }
        "one of them makes room for you next to the road." => {
            "alguien te hace sitio junto a la carretera."
        }
        "sooner or later someone will stop to look around." => {
            "tarde o temprano alguien parará a echar un vistazo."
        }
        "it doesn't hurt anymore." => "ya no duele.",
        "someone puts a scarf around your neck. the hands are small." => {
            "alguien te pone una bufanda. tiene las manos pequeñas."
        }
        "they give you two buttons to see, and a carrot." => {
            "te da dos botones para ver, y una zanahoria."
        }
        "'now you can wait here', they say." => "'ahora puedes esperar aquí', dice.",
        "the engine stops on its own." => "el motor se para solo.",
        "it smells like the garden of your house, in summer." => {
            "huele al jardín de tu casa, en verano."
        }
        "something holds your hands, very slowly." => "algo te coge las manos, muy despacio.",
        "in the morning there is one more. it looks at the road." => {
            "por la mañana hay una más. mira a la carretera."
        }
        "a seat belt clicks. not yours." => "suena un cinturón. no es el tuyo.",
        "there is only road in the mirror." => "en el espejo solo hay carretera.",
        "now you drive slowly. there is nobody to wake up." => {
            "ahora conduces despacio. no hay a quien despertar."
        }
        "nobody asks if you are there yet." => "nadie pregunta si habéis llegado ya.",
        "the hand is warm. it is the water that is cold." => {
            "la mano está caliente. lo que está frío es el agua."
        }
        "you change places. it only takes a moment." => "cambiáis de sitio. es solo un momento.",
        "from below, the lamp of the pier looks like a moon." => {
            "desde abajo, la lámpara del muelle parece una luna."
        }
        "someone gets into your car. they know how to drive it." => {
            "alguien se sube a tu coche. sabe conducirlo."
        }
        // how the next one starts
        "you have been awake for two days." => "llevas dos días sin dormir.",
        "you only closed your eyes for a second." => "solo cerraste los ojos un segundo.",
        "there is a red car." => "hay un coche rojo.",
        "you have seen it before. it was not in one piece." => {
            "lo has visto antes. no estaba entero."
        }
        "your hands smell like matches." => "las manos te huelen a cerilla.",
        "you are not wearing your coat." => "no llevas tu abrigo.",
        "there is straw inside your sleeves." => "tienes paja dentro de las mangas.",
        "someone is sleeping next to you." => "alguien duerme a tu lado.",
        "don't wake them up this time." => "esta vez no le despiertes.",
        "you fell asleep. so you are here." => "te has dormido. por eso estás aquí.",
        "the engine is still warm." => "el motor sigue caliente.",
        "your neck hurts. there is glass in your hair." => {
            "te duele el cuello. tienes cristales en el pelo."
        }
        "the car doesn't have a scratch." => "el coche no tiene ni un rasguño.",
        "there is a car. nobody is looking at it." => "hay un coche. nadie lo mira.",
        "the engine is still warm. don't look back." => "el motor sigue caliente. no mires atrás.",
        "your hands are numb, and there is water on the floor." => {
            "no sientes las manos, y hay agua en el suelo."
        }
        "someone is standing outside. it is wearing your scarf." => {
            "hay alguien ahí fuera. lleva puesta tu bufanda."
        }
        "there is earth under your nails." => "tienes tierra bajo las uñas.",
        "it still smells sweet. they have followed you." => "sigue oliendo dulce. te han seguido.",
        "you have slept with something in your hand." => "has dormido con algo en la mano.",
        "it is a very small shoe. you know whose it is." => {
            "es un zapato muy pequeño. sabes de quién es."
        }
        "you cough, and it is water." => "toses, y es agua.",
        "your clothes are dry. the floor is not." => "tu ropa está seca. el suelo no.",
        // memories
        "a tape. the label is in your handwriting." => {
            "una cinta. la etiqueta está escrita con tu letra."
        }
        "'for the long drive. so you don't fall asleep.'" => {
            "'para el viaje largo. para que no te duermas.'"
        }
        "'hello? ...it's you.'" => "'¿hola? ...eres tú.'",
        "'are you still driving?'" => "'¿sigues conduciendo?'",
        "'you said ten more minutes. that was at four.'" => {
            "'dijiste diez minutos más. eso fue a las cuatro.'"
        }
        "'i can hear the road behind you.'" => "'oigo la carretera detrás de ti.'",
        "'there is someone breathing next to you.'" => "'hay alguien respirando a tu lado.'",
        "'please. pull over.'" => "'por favor. para el coche.'",
        "two people next to a car." => "dos personas junto a un coche.",
        "one of the faces is scratched out." => "una de las caras está rayada.",
        "you are wearing that shirt." => "llevas puesta esa camisa.",
        "one coffee, 4:02." => "un café, 4:02.",
        "you remember it getting cold between your knees." => {
            "recuerdas cómo se enfriaba entre tus rodillas."
        }
        "'you can pass', he says, and he says your name." => {
            "'puedes pasar', dice, y dice tu nombre."
        }
        "you had not told him." => "tú no se lo habías dicho.",
        "you had not noticed it was missing." => "no te habías dado cuenta de que te faltaba.",
        "a road, a car, a yellow window." => "una carretera, un coche, una ventana amarilla.",
        "'we left the light on.'" => "'dejamos la luz encendida.'",
        // what they ask you
        "'why do all of them look at us?'" => "'¿por qué nos miran todos?'",
        "'he asked me for my name too.'" => "'a mí también me pidió mi nombre.'",
        "'you said that already. it was four.'" => "'eso ya lo dijiste. eran las cuatro.'",
        "'then listen to me. both hands. look at the line.'" => {
            "'entonces escúchame. las dos manos. mira la línea.'"
        }
        "'are you two alright?'" => "'¿estáis bien los dos?'",
        "'you always say that.'" => "'siempre dices eso.'",
        "'me neither.'" => "'yo tampoco.'",
        "'i am going to look for our light.'" => "'voy a buscar nuestra luz.'",
        "'then why are you driving so fast?'" => "'¿entonces por qué vas tan rápido?'",
        "'and now they can't start again?'" => "'¿y ahora no pueden volver a arrancar?'",
        "'don't stop, then.'" => "'pues no pares.'",
        "'i am sleeping. you are the one who is talking.'" => {
            "'yo estoy durmiendo. quien habla eres tú.'"
        }
        "'only you.'" => "'solo a ti.'",
        "'that is what you said at 4:12.'" => "'eso es lo que dijiste a las 4:12.'",
        "'i am trying.'" => "'lo estoy intentando.'",
        "'i have been trying the whole night.'" => "'llevo intentándolo toda la noche.'",
        "you don't say anything." => "no dices nada.",
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::text::{LETTER, squares};

    /// what is written the same in every language, or is not for the player
    const SAME: [&str; 18] = [
        "CARGO_PKG_VERSION",
        "speed.txt",
        "NO",
        "the road dreams back",
        "THE ROAD DREAMS BACK",
        "THE ROAD",
        "DREAMS BACK",
        "ENGLISH",
        "ESPAÑOL",
        "FM 4.12",
        "412 AM",
        "GAS",
        "MOTEL",
        "CLIPPER",
        "W A S D",
        "SHIFT",
        "TAB",
        "ESC",
    ];
    /// files without words for the player
    const SILENT: [&str; 9] = [
        "tests.rs",
        "debug.rs",
        "spanish.rs",
        "labels.rs",
        "audio.rs",
        "dreams.rs",
        "settings.rs",
        "window.rs",
        "main.rs",
    ];

    /// everything between quotes that has some words
    fn texts() -> Vec<String> {
        let mut texts = Vec::new();
        for folder in ["src", "src/game"] {
            for file in std::fs::read_dir(folder).unwrap() {
                let path = file.unwrap().path();
                let name = path.file_name().unwrap().to_str().unwrap();
                if path.is_dir() || SILENT.contains(&name) {
                    continue;
                }
                let code = std::fs::read_to_string(&path).unwrap();
                let code = code.split("#[cfg(test)]\nmod").next().unwrap();
                for line in code.lines().filter(|line| !line.trim().starts_with("//")) {
                    texts.extend(line.split('"').skip(1).step_by(2).map(str::to_string));
                }
            }
        }
        texts.retain(|text| {
            let letters = text.chars().filter(|letter| letter.is_alphabetic());
            let roman = text.chars().all(|letter| "IVX".contains(letter));
            letters.count() > 1 && !roman && !text.contains('{') && !text.starts_with("0123")
                || in_spanish(text).is_some()
        });
        texts
    }

    #[test]
    fn everything_is_said_in_spanish() {
        let texts = texts();
        assert!(texts.len() > 700, "{}", texts.len());
        for text in texts.iter().filter(|text| !SAME.contains(&text.as_str())) {
            let Some(spanish) = in_spanish(text) else {
                panic!("not in Spanish: {text}");
            };
            let long = spanish.chars().count();
            assert!(long * LETTER < crate::WIDTH, "too long: {spanish}");
            for letter in spanish.chars().filter(|&letter| letter != ' ') {
                assert_ne!(squares(letter).count(), 0, "no glyph for {letter}");
            }
            // a voice is still a voice
            assert_eq!(text.starts_with('\''), spanish.starts_with('\''), "{text}");
            // the counter has four wheels
            if [
                "help", "dad?", "stop", "turn", "back", "not-", "here", "wake",
            ]
            .contains(&text.as_str())
            {
                assert_eq!(long, 4, "{spanish}");
            }
            // some things are asked twice
            assert_eq!(in_spanish(spanish).unwrap_or(spanish), spanish);
        }
    }
}
