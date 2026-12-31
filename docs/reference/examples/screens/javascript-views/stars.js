// Draws five stars, and tells Lidra which one was pressed.
export function view(place) {
  let now
  const stars = [1, 2, 3, 4, 5].map((n) => {
    const star = document.createElement('button')
    star.style.color = place.colors.accent
    star.onclick = () => now.tell(n)
    place.node.append(star)
    return star
  })
  return {
    show(inputs) {
      now = inputs
      stars.forEach((star, at) => { star.textContent = at < now.count ? '★' : '☆' })
    },
    gone() {},
  }
}
