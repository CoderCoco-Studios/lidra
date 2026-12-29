`heating.lid` runs the heater of a holiday house by typed commands: `want 20` sets the temperature, `now 15`
tells what it is, and after each command it shows `heater on` or `heater off`.

The owners forget to turn the heating down when they leave, and it costs them a lot. Add two commands:

- `leave` turns the heating off while nobody is there.
- `back` puts it on again at the temperature they had before.

    want 20
    leave
    now 12        shows heater off
    back          shows heater on
