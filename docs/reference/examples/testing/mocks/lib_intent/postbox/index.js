export class Transporter {
  constructor(host) { this.host = host; this.sent = 0 }
  sendMail(mail) { throw new Error(`cannot reach ${this.host}`) }
  count() { return this.sent }
}
export const connect = (host) => new Transporter(host);
