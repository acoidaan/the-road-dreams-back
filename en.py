#!/usr/bin/env python3
"""python3 en.py: write en/index.html, the page in English, from index.html

Each pair is a text in Spanish and the same one in English. It stops if a text is not in the page
anymore, or if something in Spanish is left."""
import pathlib
import re

here = pathlib.Path(__file__).parent
page = (here / "index.html").read_text()

PAIRS = r"""
<html lang="es">
<html lang="en">
<title>The Road Dreams Back: los doce finales</title>
<title>The Road Dreams Back: the twelve endings</title>
content="Mapa y guía de los doce finales de The Road Dreams Back. Cuenta todos los secretos del juego."
content="Map and guide of the twelve endings of The Road Dreams Back. It tells every secret of the game."
content="The Road Dreams Back: los doce finales"
content="The Road Dreams Back: the twelve endings"
content="A cuáles puedes ir desde cada uno y cómo sacarlos. Con spoilers."
content="Which ones you can go to from each one, and how to get them. With spoilers."
"img/road.woff2"
"../img/road.woff2"
url(img/road.woff2)
url(../img/road.woff2)
aria-label="Apartados"
aria-label="Sections"
id="t-mapa">Mapa<
id="t-mapa">Map<
id="t-guia">Guía<
id="t-guia">Guide<
<a href="en/" id="t-lang" lang="en" hreflang="en">English</a>
<a href="../" id="t-lang" lang="es" hreflang="es">Español</a>
srcset="img/tall.png"
srcset="../img/tall.png"
src="img/hero.png"
src="../img/hero.png"
alt="Una parada de autobús iluminada en medio de la niebla, de noche, junto a la carretera"
alt="A bus stop with a light on, in the fog, at night, next to the road"
<h1>Los doce finales</h1>
<h1>The twelve endings</h1>
<p>A cuáles puedes ir desde cada uno y cómo sacarlos. Cuenta todos los secretos del juego.</p>
<p>Which ones you can go to from each one, and how to get them. It tells every secret of the game.</p>
<a href="#guia">Ver la guía</a>
<a href="#guia">See the guide</a>
latest">Descargar el juego</a></span>
latest">Download the game</a></span>
<h2>El ojo y sus caminos</h2>
<h2>The eye and its roads</h2>
<h2>Guía del 100%</h2>
<h2>Guide to 100%</h2>
<p>Los doce finales se pueden sacar en doce sueños, con algo de suerte en LEFT BEHIND. Marca los que tengas y se encenderá su foto; se guarda en este navegador.</p>
<p>You can get the twelve endings in twelve dreams, with some luck in LEFT BEHIND. Tick the ones you have and their picture lights up. It is saved in this browser.</p>
<h3>Antes de empezar</h3>
<h3>Before you start</h3>
<b>Puedes cerrar el juego cuando quieras.</b> Se guardan los finales, los recuerdos, las respuestas y las piezas. Al volver, elige CONTINUAR: despiertas en la parada, en un viaje distinto.
<b>You can close the game whenever you want.</b> It keeps your endings, memories, answers and parts. When you come back, choose CONTINUE: you wake up at the bus stop, on a different trip.
<b>NUEVA PARTIDA lo borra todo</b>, también los finales.
<b>NEW GAME deletes everything</b>, the endings too.
<b>El juego está en español y en inglés.</b> Se cambia en el menú de la parada o en los ajustes. Aquí los finales salen con los dos nombres.
<b>The game is in English and Spanish.</b> You can change it in the menu of the bus stop or in the settings.
<b>Cada final te da una pista de otro</b> que aún no has soñado. Sale en ámbar, abajo, antes de cerrar los ojos.
<b>Each ending gives you a hint of another one</b> that you haven't dreamt yet. It comes out in amber, at the bottom, before you close your eyes.
<b>Tab</b> abre y cierra lo que tienes. Con el ratón giras cada cosa, y lo que falta te da una pista.
<b>Tab</b> opens and closes what you have. Turn each thing with the mouse. What is missing gives you a hint.
<b>E</b> usa lo que miras y te sube o baja del coche casi parado. Mantén <b>E</b> para empujar.
<b>E</b> uses what you look at, and gets you in or out of the car when it has almost stopped. Hold <b>E</b> to push.
<b>La llamada y el peaje son obligatorios.</b> La carretera te devuelve hasta que los hagas.
<b>You can't skip the call or the toll.</b> The road takes you back until you do them.
<b>Los otros cuatro recuerdos se pueden saltar.</b> Pasa de largo cuatro veces seguidas y la carretera se rinde.
<b>You can skip the other four memories.</b> Drive past them four times in a row and the road gives up.
<h3>Lo que te frena</h3>
<h3>What stops you</h3>
<b>Gasolina.</b> Coge el bidón junto a los surtidores, llénalo, vuelve al coche y pulsa E.
<b>Gas.</b> Take the can next to the pumps, fill it, go back to the car and press E.
<b>Árbol.</b> Mantén E para empujarlo.
<b>Tree.</b> Hold E to push it.
<b>Gasolina otra vez.</b> Este segundo llenado dura para siempre.
<b>Gas again.</b> This second tank lasts forever.
<b>Cama.</b> Igual que el árbol.
<b>Bed.</b> The same as the tree.
<b>Peaje.</b> Gana la partida de cerillas.
<b>Toll.</b> Win the game of matches.
<b>Puerta.</b> Llama varias veces con E.
<b>Door.</b> Knock several times with E.
<h3 id="ruta">La ruta más corta</h3>
<h3 id="ruta">The shortest route</h3>
<p>El orden importa: los primeros no necesitan recuerdos, y el dibujo de la casa se deja para el final a propósito.</p>
<p>The order matters: the first ones don't need memories, and the drawing of the house is left for the end on purpose.</p>
<b>Hasta el paso 11, no contestes al asiento trasero.</b> Espera 14 segundos y se callará. Si dices la verdad, cierras THE EMPTY SEAT; si mientes a las cuatro, te sale antes de tiempo.
<b>Until step 11, don't answer the back seat.</b> Wait 14 seconds and it goes quiet. If you tell the truth, you close THE EMPTY SEAT. If you lie to all four, you get it too early.
<h3>Los 6 recuerdos</h3>
<h3>The 6 memories</h3>
<h3>Final por final</h3>
<h3>Ending by ending</h3>
<h3>Piezas del coche</h3>
<h3>Parts of the car</h3>
<p>No hacen falta para ningún final. LEFT BEHIND te quita el radar y los faros; AWAKE te quita las tres.</p>
<p>No ending needs them. LEFT BEHIND takes the radar and the fog lamps from you, and AWAKE takes all three.</p>
<b class="w">Destornillador</b><div>En la primera gasolinera. Sin él no puedes sacar las otras dos.</div>
<b class="w">Screwdriver</b><div>At the first gas station. You can't take the other two out without it.</div>
<div>En un coche averiado después del árbol.</div>
<div>In a broken car after the tree.</div>
<b class="w">Faros antiniebla</b><div>En otro coche averiado después del peaje. Alumbran más lejos.</div>
<b class="w">Fog lamps</b><div>In another broken car after the toll. They light further.</div>
Sacado del código de la versión 0.1.6. Las fotos son del juego. <a href="https://github.com/acoidaan/the-road-dreams-back/releases/latest">Descargar el juego</a>
Taken from the code of version 0.1.6. The pictures are from the game. <a href="https://github.com/acoidaan/the-road-dreams-back/releases/latest">Download the game</a>
['LA PARADA','aquí despiertas']
['THE BUS STOP','you wake up here']
'en cualquier punto','Aléjate a pie más de 120 m de la carretera.','Algunos espantapájaros cambian de aspecto.'
'anywhere','Walk more than 120 m away from the road.','Some scarecrows look different.'
'muelle','Mira al agua 3 veces desde el muelle.','Hay un rastro de agua en la parada.'
'pier','Look at the water 3 times from the pier.','There is a trail of water at the bus stop.'
'nieve','Quédate quieto 45 segundos en la nieve.','Hay un muñeco de nieve en la parada.'
'snow','Stand still for 45 seconds in the snow.','There is a snowman at the bus stop.'
'gasolinera o casa','Deja el coche solo y sin mirarlo hasta que te lo roben. Pasa en la segunda gasolinera o, en otros viajes, en la casa.','Pierdes las piezas, salvo el destornillador.'
'gas station or house','Leave the car alone, without looking at it, until someone steals it. It happens at the second gas station or, on other trips, at the house.','You lose the parts, except for the screwdriver.'
'cama','Acuéstate en la cama que corta la carretera.','La cama ya está ocupada.'
'bed','Lie down on the bed that blocks the road.','Someone is already in the bed.'
'peaje','Pierde la partida de cerillas.','Quien espera en el peaje tiene tu cara.'
'toll','Lose the game of matches.','Whoever waits at the toll has your face.'
'flores','Deja que se te cierren los ojos 4 veces al conducir.','Crecen flores en la parada.'
'flowers','Let your eyes close 4 times while you drive.','Flowers grow at the bus stop.'
'en el coche','Miente a las 4 preguntas del asiento trasero en un mismo sueño.','Hay un coche de juguete en el banco.'
'in the car','Lie to the 4 questions from the back seat in the same dream.','There is a toy car on the bench.'
'árbol','Mira al conductor del coche estrellado cuando te falte algún recuerdo.','Tu coche es el rojo.'
'tree','Look at the driver of the crashed car while you are missing a memory.','Your car is the red one.'
'árbol, coche rojo','Llega al árbol con el coche rojo cuando aún te falte algún recuerdo.','Hay flores en el árbol.'
'tree, red car','Get to the tree in the red car while you are still missing a memory.','There are flowers at the tree.'
'árbol, 6 recuerdos','Mira al conductor con los 6 recuerdos y aguanta despierto hasta frenar y mirar atrás.','Empiezas sin recuerdos, respuestas ni piezas.'
'tree, 6 memories','Look at the driver with the 6 memories, and stay awake until you brake and look back.','You start without memories, answers or parts.'
'hacia atrás','Conduce en sentido contrario y despierta a quien duerme en la parada.','Alguien duerme a tu lado en el banco.'
'the other way','Turn the car around and wake up whoever sleeps at the bus stop.','Someone sleeps next to you on the bench.'
['','EL CAMPO','EL AGUA','EL FRÍO','TE QUEDAS ATRÁS','LA CAMA','LA SILLA','EL JARDÍN','EL ASIENTO VACÍO','EL SIGUIENTE','EL COCHE ROJO','DESPIERTAS','MARCHA ATRÁS']
Array(13).fill('')
['','la carretera no puede seguirte por la hierba.','al final de un muelle, alguien saluda. saluda tú.','la nieve solo te pide que te quedes quieto.','un coche que se queda solo no se queda solo.','hay una cama en la carretera. está hecha.','el hombre del peaje nunca pierde. ¿y si pierdes tú?','al final huele dulce. cierra los ojos.','alguien pequeño te pregunta cosas. miéntele.','en el último árbol hay alguien al volante. ve a mirar.','el próximo coche es rojo. no te pares a recordar.','seis cosas que recordar. luego, quien conduce.','la carretera también va hacia el otro lado.']
['','the road can\'t follow you into the grass.','at the end of a pier, someone waves. wave back.','the snow only asks you to stand still.','a car that is left alone doesn\'t stay alone.','there is a bed in the road. it is made.','the man of the toll never loses. what if you do?','it smells sweet at the end. close your eyes.','someone small asks you things. lie to them.','at the last tree there is a driver. go and look.','the next car is red. don\'t stop to remember.','six things to remember. then, the driver.','the road also goes the other way.']
['La parada de autobús','Un espantapájaros en el trigo, de noche','Un muelle con una farola encendida','Cuatro muñecos de nieve te miran','Tu coche solo frente a la casa','Una cama con manta roja en medio de la carretera','Alguien con tu abrigo camina hacia tu coche desde el peaje','Una flor más alta que tú','Alguien se asoma en el retrovisor','Un coche rojo contra un árbol','El árbol, desde dentro del coche rojo','Alguien en la carretera, delante de los faros','Alguien duerme en el banco de la parada']
['The bus stop','A scarecrow in the wheat, at night','A pier with a street lamp on','Four snowmen look at you','Your car alone in front of the house','A bed with a red blanket in the middle of the road','Someone with your coat walks from the toll to your car','A flower taller than you','Someone shows up in the rear mirror','A red car against a tree','The tree, from inside the red car','Someone in the road, in front of the headlights','Someone sleeps on the bench of the bus stop']
src="img/${i}.png"
src="../img/${i}.png"
'antes, THE NEXT ONE'
'THE NEXT ONE first'
'cerrado ahora'
'closed now'
'si no has ganado':'ya has ganado'
'if you haven\'t won':'you have won'
'si tienes los 6 recuerdos'
'with the 6 memories'
'estás aquí'
'you are here'
${on?'Desde '+en(on):'Al empezar'} puedes ir a ${yes.length} finales${maybe.length?`, y a ${maybe.map(en).join(' y ')} según lo que hayas hecho`:''}. ${on?'Tócalo otra vez para volver al principio.':'Toca uno para ver a cuáles puedes ir desde él.'}
${on?'From '+en(on):'From the start'} you can go to ${yes.length} endings${maybe.length?`, and to ${maybe.map(en).join(' and ')} depending on what you have done`:''}. ${on?'Press it again to go back to the start.':'Press one to see where you can go from it.'}
`Necesita ${en(NEXT)} justo antes.`
`It needs ${en(NEXT)} right before.`
'El coche estrellado es ahora el tuyo.'
'The crashed car is yours now.'
`Para llegar aquí has ganado en el peaje, y no se juega otra vez hasta pasar por ${en(AWAKE)}.`
`To get here you have won at the toll, and he doesn't play again until you go through ${en(AWAKE)}.`
${on?e[0]:'Al empezar'}
${on?e[0]:'At the start'}
>Ver los pasos en la guía<
>See the steps in the guide<
<dt>Cómo pasa</dt>
<dt>How it happens</dt>
<dt>Al despertar</dt>
<dt>When you wake up</dt>
<dt>Puedes ir a</dt>
<dt>You can go to</dt>
<dt>Depende</dt><dd>${maybe.includes(CHAIR)?en(CHAIR)+', si todavía no has ganado en el peaje. ':''}${on===AWAKE?'Para repetir ':''}${en(AWAKE)}${on===AWAKE?' necesitas reunir otra vez':', si tienes'} los 6 recuerdos. Con ellos se cierran ${en(NEXT)} y ${en(RED)}.
<dt>It depends</dt><dd>${maybe.includes(CHAIR)?en(CHAIR)+', if you haven\'t won at the toll yet. ':''}${on===AWAKE?'To repeat ':''}${en(AWAKE)}${on===AWAKE?' you need to find again':', if you have'} the 6 memories. They close ${en(NEXT)} and ${en(RED)}.
<dt>No puedes ir a</dt>
<dt>You can't go to</dt>
<dt>Cuidado</dt><dd>${en(8)} se cierra si has dicho la verdad al asiento trasero, hasta pasar por ${en(AWAKE)}.
<dt>Careful</dt><dd>${en(8)} closes if you have told the truth to the back seat, until you go through ${en(AWAKE)}.
12:{need:'Nada.',s:['Al despertar, sube al coche y da la vuelta: conduce alejándote de la gasolinera.','A 520 m aparece otra parada igual, con alguien dormido en el banco.','Baja y pulsa E sobre quien duerme.'],tip:'No necesitas gasolina: el depósito solo se gasta hacia delante.'}
12:{need:'Nothing.',s:['When you wake up, get in the car and turn around: drive away from the gas station.','At 520 m there is another bus stop like the first one, with someone asleep on the bench.','Get out and press E on them.'],tip:'You don\'t need gas: the tank only goes down when you drive forward.'}
1:{need:'Nada.',s:['Nada más despertar, a pie, aléjate de la carretera en línea recta.','Mantén Mayús para correr. A 55 m la carretera te avisa.','Sigue hasta pasar los 120 m.'],tip:'Ve de lado, no a lo largo de la carretera: si caminas junto a ella, vuelves al coche.'}
1:{need:'Nothing.',s:['As soon as you wake up, on foot, walk away from the road in a straight line.','Hold Shift to run. At 55 m the road warns you.','Keep going past 120 m.'],tip:'Go sideways, not along the road: if you walk next to it, you end up back at the car.'}
2:{need:'Nada.',s:['Llena el bidón en la primera gasolinera, contesta al teléfono y empuja el árbol.','En la marisma, busca un muelle con una farola.','Camina hasta el final y pulsa E sobre el agua tres veces.'],tip:'Todos los viajes tienen un muelle, pero cambia de sitio: casi siempre está a unos 1430, 1495, 1625 o 1690 m.'}
2:{need:'Nothing.',s:['Fill the can at the first gas station, answer the phone and push the tree.','In the marsh, look for a pier with a street lamp.','Walk to the end and press E on the water three times.'],tip:'Every trip has a pier, but it moves: it is almost always at around 1430, 1495, 1625 or 1690 m.'}
3:{need:'Haber pasado el motel.',s:['Conduce hasta la nieve, entre 1760 y 2360 m.','Baja del coche en un sitio sin techo.','No te muevas en 45 segundos. Puedes mirar alrededor.'],tip:'Oirás tres avisos. No te sientes ni entres en la gasolinera: ahí el tiempo no cuenta.'}
3:{need:'To be past the motel.',s:['Drive to the snow, between 1760 and 2360 m.','Get out of the car somewhere without a roof.','Don\'t move for 45 seconds. You can look around.'],tip:'You get three warnings. Don\'t sit down or go into the gas station: time doesn\'t count there.'}
4:{need:'Llegar a la segunda gasolinera, 2080 m, o a la casa, 3120 m.',s:['Aparca y entra en el edificio, a más de 9 m del coche y sin verlo.','Espera unos 12 segundos hasta «¿esa ha sido la puerta del coche?».','No mires el coche en otros 11 segundos. Arranca y se va.'],tip:'Cada viaje usa solo uno de los dos sitios. Si en medio minuto no pasa nada, es el otro. Si ves al ladrón, no vuelve a intentarlo en ese sueño. Para probar otro viaje, cierra el juego y vuelve a abrirlo.'}
4:{need:'To get to the second gas station, 2080 m, or to the house, 3120 m.',s:['Park and go into the building, more than 9 m away from the car and without seeing it.','Wait around 12 seconds until “was that the door of the car?”.','Don\'t look at the car for another 11 seconds. It starts and leaves.'],tip:'Each trip uses only one of the two places. If nothing happens in half a minute, it is the other one. If you see the thief, they don\'t try again in that dream. To try another trip, close the game and open it again.'}
5:{need:'Llegar a la cama, 2360 m.',s:['Baja y empuja la cama fuera de la carretera manteniendo E.','Cuando esté apartada, acércate otra vez.','Pulsa E para acostarte.'],tip:'Primero hay que apartarla. Mientras corta el paso solo deja empujar.'}
5:{need:'To get to the bed, 2360 m.',s:['Get out and hold E to push the bed off the road.','When it is out of the way, go near it again.','Press E to lie down.'],tip:'You have to move it first. While it blocks the road you can only push it.'}
6:{need:'No haber ganado todavía en el peaje, 2600 m.',s:['Siéntate a la mesa.','En tu turno, pulsa S para encender las cerillas ante tu cara.','Pierde tus tres velas.'],tip:'Sácalo antes de ganar. Cuando tienes tu nombre, la barrera queda abierta y no hay partida.'}
6:{need:'Not to have won at the toll yet, 2600 m.',s:['Sit down at the table.','On your turn, press S to strike the matches in front of your face.','Lose your three candles.'],tip:'Get it before you win. Once you have your name, the barrier stays open and there is no game.'}
9:{need:'Que te falte al menos un recuerdo.',s:['Gana en el peaje y pasa la casa sin coger el dibujo.','Llama a la puerta de 3390 m y sigue hasta el árbol, a 4160 m.','Baja y pulsa E sobre el conductor del coche estrellado.'],tip:'Al saltarte el dibujo, la carretera te devuelve tres veces. A la cuarta te deja pasar.'}
9:{need:'To be missing at least one memory.',s:['Win at the toll and drive past the house without taking the drawing.','Knock on the door at 3390 m and go on to the tree, at 4160 m.','Get out and press E on the driver of the crashed car.'],tip:'When you skip the drawing, the road takes you back three times. The fourth time it lets you through.'}
10:{need:'Que el sueño anterior acabe en THE NEXT ONE y que siga faltando un recuerdo.',s:['Despiertas con el coche rojo. Vuelve a pasar la casa sin coger el dibujo.','Conduce hasta el árbol, a 4160 m.','El volante gira solo en los últimos metros.'],tip:'Evita cualquier otro final por el camino, también THE EMPTY SEAT: no contestes al asiento trasero. Si te atrapa uno, repite THE NEXT ONE.'}
10:{need:'The dream before has to end in THE NEXT ONE, and you still have to be missing a memory.',s:['You wake up with the red car. Drive past the house again without taking the drawing.','Drive to the tree, at 4160 m.','The wheel turns on its own in the last meters.'],tip:'Avoid any other ending on the way, THE EMPTY SEAT too: don\'t answer the back seat. If one catches you, do THE NEXT ONE again.'}
7:{need:'Pasar la puerta de 3390 m.',s:['Conduce entre las flores, entre 3390 y 3900 m, sin parar.','No pulses E cuando se te cierren los ojos.','Deja que se cierren del todo cuatro veces.'],tip:'Cada vez tarda unos 10 segundos y te devuelve 45 m. Si frenas, te despejas.'}
7:{need:'To get through the door at 3390 m.',s:['Drive through the flowers, between 3390 and 3900 m, without stopping.','Don\'t press E when your eyes start to close.','Let them close completely four times.'],tip:'Each time takes around 10 seconds and puts you 45 m back. Braking wakes you up.'}
8:{need:'Tener la foto del motel y no haber dicho nunca la verdad al asiento trasero.',s:['Conduce. Te preguntarán cerca de 1790, 2130, 2790 y 3560 m.','Responde siempre con 1: CASI, NO HAY NADIE, VUELVE A DORMIR y SOLO LES ESTOY DANDO UN RESPIRO.','Tras la cuarta mentira termina el sueño.'],tip:'Contesta antes de 14 segundos: el silencio no cuenta como mentira. No conduzcas muy lento o no preguntará. La respuesta de la llamada no afecta.'}
8:{need:'To have the photograph of the motel, and never to have told the truth to the back seat.',s:['Drive. They ask you near 1790, 2130, 2790 and 3560 m.','Always answer with 1: ALMOST, THERE IS NOBODY, GO BACK TO SLEEP and I AM ONLY RESTING THEM.','The dream ends after the fourth lie.'],tip:'Answer within 14 seconds: silence is not a lie. Don\'t drive too slowly or they won\'t ask. What you say in the call doesn\'t matter here.'}
11:{need:'Los 6 recuerdos.',s:['Llega al árbol, a 4160 m, y pulsa E sobre el conductor.','Conduces algo más de 1 km de noche. El coche acelera solo: mantén el carril y pulsa E cada vez que se cierren los ojos.','Al ver a alguien en la carretera, frena con S hasta parar.','Gira la cámara hacia atrás y mira el asiento.'],tip:'Cada verdad que hayas dicho te despierta una vez. Responde con 2 a las preguntas antes de llegar. Si te duermes, sigues desde un punto cercano. Pisar la grava también espabila.'}
11:{need:'The 6 memories.',s:['Get to the tree, at 4160 m, and press E on the driver.','You drive for a bit more than 1 km at night. The car speeds up on its own: stay in your lane and press E each time your eyes close.','When you see someone in the road, brake with S until you stop.','Look back at the seat.'],tip:'Each truth you have told wakes you up once. Answer the questions with 2 before you get there. If you fall asleep, you go on from somewhere near. Driving on the gravel also wakes you up.'}
[2,'Solo tienes que llegar al muelle.'],[4,'Prueba en la segunda gasolinera. Si no pasa nada, cierra, vuelve a abrir el juego y prueba otra vez. No sigas hasta la casa: tendrías que ganar en el peaje.'],[12,'Da la vuelta nada más despertar.'],[1,'Corre campo a través.'],[3,'Coge por el camino la cinta, la llamada y la foto. Di la verdad en la llamada.'],[5,'Coge el ticket.'],[6,'Pierde a propósito.'],[9,'Gana en el peaje. No cojas el dibujo.'],[10,'Sigue sin coger el dibujo.'],[7,'Ahora sí, coge el dibujo.'],[8,'Miente a todo.'],[11,'Ya tienes los 6. Di la verdad a todo.']
[2,'You only have to get to the pier.'],[4,'Try at the second gas station. If nothing happens, close the game, open it and try again. Don\'t go on to the house: you would have to win at the toll.'],[12,'Turn around as soon as you wake up.'],[1,'Run across the field.'],[3,'Get the tape, the call and the photograph on the way. Tell the truth in the call.'],[5,'Take the receipt.'],[6,'Lose on purpose.'],[9,'Win at the toll. Don\'t take the drawing.'],[10,'Still don\'t take the drawing.'],[7,'Now take the drawing.'],[8,'Lie to everything.'],[11,'You have all 6 now. Tell the truth to everything.']
[['La cinta','520 m','En el mostrador de la primera gasolinera.'],['La llamada','1040 m','En la cabina. Contesta y di la verdad con 2: ayuda en AWAKE.'],['La foto','1560 m','En el motel. La habitación 4 está cerrada: llama a la otra puerta 4, la última, y coge la llave del suelo. La foto está dentro. La puerta se cierra: espera unos 20 segundos.'],['El ticket','2080 m','En el mostrador de la segunda gasolinera.'],['Tu nombre','2600 m','En el peaje. Gana la partida.'],['El dibujo','3120 m','Dentro de la casa.']]
[['The tape','520 m','On the counter of the first gas station.'],['The call','1040 m','In the phone box. Answer it and tell the truth with 2: it helps in AWAKE.'],['The photograph','1560 m','At the motel. Room 4 is locked: knock on the other door with a 4, the last one, and take the key from the floor. The photograph is inside. The door closes: wait around 20 seconds.'],['The receipt','2080 m','On the counter of the second gas station.'],['Your name','2600 m','At the toll. Win the game.'],['The drawing','3120 m','Inside the house.']]
<b>Cómo ganar.</b> Al repartir te dicen cuántas se encenderán y cuántas no; lleva la cuenta. Con Espacio agitas la siguiente una vez por caja: si suena llena se enciende, si suena hueca no. Si se enciende, W a su cara. Si no, S a la tuya, y juegas otra vez. Si dudas, elige W cuando queden más buenas que malas.
<b>How to win.</b> Each new box says how many matches will light and how many won\'t. Keep count. Space shakes the next one, once per box: if it sounds full it will light, if it sounds hollow it won\'t. If it will light, W for his face. If not, S for yours, and you play again. If you don\'t know, choose W when there are more good ones than bad ones left.
Pista del juego: «${H[i]}»
Hint of the game: “${H[i]}”
> Conseguido<
> Got it<
<b>Necesitas:</b>
<b>You need:</b>
<b>Ten en cuenta:</b>
<b>Keep in mind:</b>
<b>Al despertar:</b>
<b>When you wake up:</b>
 de 12 finales`
 of 12 endings`
"""

lines = PAIRS.strip("\n").split("\n")
assert len(lines) % 2 == 0, "a text without its pair"
pairs = list(zip(lines[::2], lines[1::2]))
# the long ones first, some are inside others
for spanish, english in sorted(pairs, key=lambda pair: -len(pair[0])):
    assert page.count(spanish) == 1, f"{page.count(spanish)} times: {spanish}"
    page = page.replace(spanish, english)

left = re.sub(r"<style>.*?</style>|Español", "", page, flags=re.S)
found = re.findall(r".{0,30}(?:[áéíóúñ¿¡«]|\b(?:el|los|las|una|que|con|del|para)\b).{0,30}", left)
assert not found, found
(here / "en").mkdir(exist_ok=True)
(here / "en/index.html").write_text(page)
