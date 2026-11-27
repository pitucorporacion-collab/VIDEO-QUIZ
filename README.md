# VIDEO QUIZ

Reproductor automático de cuestionarios en formato audiovisual 16:9.

## Primera versión
- Las preguntas se muestran automáticamente.
- 5 segundos para pensar la respuesta.
- Se revela la opción correcta durante 3 segundos.
- 10 segundos de intervalo antes de la siguiente pregunta.
- No hay botones de respuesta ni interacción del espectador.
- No requiere IA, servicios externos ni dependencias.

## Cargar preguntas
Por ahora, las preguntas de demostración están en el arreglo `questions` dentro de `index.html`. Cada pregunta usa esta estructura:

```js
{
  question: "Texto de la pregunta",
  options: ["Opción A", "Opción B", "Opción C", "Opción D"],
  correct: 0, // 0=A, 1=B, 2=C, 3=D
  explanation: "Explicación opcional"
}
```

Cuando me pases las preguntas y las respuestas correctas, las incorporo al proyecto.

## Verlo en el navegador
Activá GitHub Pages desde **Settings → Pages → Deploy from a branch → main → /(root)**. Después se podrá abrir desde la URL de GitHub Pages del repositorio.
