# Night Notes

Proyecto de Ray Casting para Graficas por Computadora.

El juego consiste en explorar un laberinto oscuro en primera persona, encontrar todas las notas escondidas y luego llegar a la salida.

## Como correr

```bash
cargo run --release
```

Tambien puede correr en modo normal:

```bash
cargo run
```

## Controles

- `Enter`: iniciar desde la pantalla de bienvenida
- `1`, `2`, `3`: seleccionar nivel
- `W`: avanzar
- `S`: retroceder
- `A`: girar a la izquierda
- `D`: girar a la derecha
- `Mouse`: rotar horizontalmente
- `Esc`: salir

## Simbolos del mapa

El nivel se carga desde `maze.txt`.

- `p`: posicion inicial del jugador
- `#`: pared normal
- `R`: pared roja
- `B`: pared azul
- `M`: pared morada
- `T`: pared verde
- `n`: nota escondida
- `g`: salida
- `e`: enemigo
- espacio: camino libre

## Caracteristicas

- Raycasting en primera persona
- Movimiento hacia adelante y atras
- Rotacion con teclado y mouse
- Colisiones contra paredes
- Mapa personalizado cargado desde archivo de texto
- Colores distintos para paredes diferentes
- Minimap en una esquina
- FPS desplegado en el titulo de la ventana
- Musica de fondo y efectos de sonido
- Pantalla de bienvenida
- Pantalla de exito
- Sprite animado para las notas escondidas
- Tres niveles seleccionables
- Enemigo que persigue lentamente al jugador
- Pantalla de derrota si el enemigo alcanza al jugador
