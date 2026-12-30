// Draws samples as a line, and tells Lidra where the pointer pressed.
export function view(place) {
  const canvas = document.createElement('canvas')
  place.node.append(canvas)
  let now
  canvas.onclick = (event) => {
    if (!now) return
    const at = Math.floor((event.offsetX / canvas.clientWidth) * now.samples.length)
    now.tell({ Picked: { at, loud: now.samples[at] } })
  }
  canvas.ondblclick = () => now && now.tell('Cleared')
  return {
    show(inputs) {
      now = inputs
      canvas.width = place.node.clientWidth
      canvas.height = place.node.clientHeight
      const pen = canvas.getContext('2d')
      pen.strokeStyle = now.pen_set.thick ? place.colors.accent : place.colors.ink
      pen.lineWidth = now.pen_set.thick ? 3 : 1
      pen.beginPath()
      now.samples.forEach((loud, at) => {
        pen.lineTo((at / now.samples.length) * canvas.width, (0.5 - loud / 2) * canvas.height)
      })
      pen.stroke()
    },
    gone() {},
  }
}
