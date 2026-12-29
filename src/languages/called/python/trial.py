
# Sends values through a package and back, for `lidra export`.
count = 0
with open(sys.argv[1]) as lines:
    for line in lines:
        at, _, given = line.rstrip("\n").partition(" ")
        try:
            made = it._library.tried(*tried[int(at)], bytes.fromhex(given)).hex()
        except _lidra.LidraError:
            # A value that breaks a rule of its type has no way through.
            continue
        except Exception as why:
            made = repr(why)
        if made != given:
            print(f"{at} {given}\n{made}")
            sys.exit(1)
        count += 1
print(count)
