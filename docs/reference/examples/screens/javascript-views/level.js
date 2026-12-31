// Shows how loud the microphone hears, as a bar, and tells Lidra when it is loud.
export function view(place) {
  const bar = document.createElement('div')
  bar.style.height = '100%'
  bar.style.background = place.colors.accent
  place.node.append(bar)
  let now, stream, timer
  navigator.mediaDevices.getUserMedia({ audio: true }).then((got) => {
    stream = got
    const sound = new AudioContext()
    const meter = sound.createAnalyser()
    sound.createMediaStreamSource(stream).connect(meter)
    const heard = new Uint8Array(meter.fftSize)
    timer = setInterval(() => {
      meter.getByteTimeDomainData(heard)
      const loud = Math.max(...heard) - 128
      bar.style.width = `${loud}%`
      if (now && loud > now.limit) now.tell(loud)
    }, 100)
  }, (why) => now && now.failed(String(why.message)))
  return {
    show(inputs) { now = inputs },
    gone() {
      clearInterval(timer)
      stream?.getTracks().forEach((track) => track.stop())
    },
  }
}
