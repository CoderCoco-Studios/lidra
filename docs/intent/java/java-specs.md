# Java libraries: specs

Design: [java-design.md](java-design.md). `[x]` implemented, `[ ]` to do, `[D]` deferred.

## Types

- [x] **JAVA-001**: When a program imports from a Java library, the tool shall read its public classes from their class files, without starting Java.
- [x] **JAVA-002**: The tool shall map Java's types as the table in the design says.
- [x] **JAVA-003**: The shape shall name inputs as the class file does, otherwise as the library's source does, and otherwise `first`, `second` and so on.
- [x] **JAVA-004**: If a Java function gives `null` where its shape says a value, then the call shall fail, name the function and suggest `Option`.
- [x] **JAVA-005**: Where a result is marked `@Nullable`, by an annotation of any package, the shape shall say `Option`.
- [x] **JAVA-006**: If a library has several public classes with an imported name, then the check shall list them with their packages.
- [x] **JAVA-007**: Java's own classes shall need no package line, only `needs java`.

## Errors

- [x] **JAVA-008**: When Java throws an exception, the call shall fail with a `JavaError` that has its words, its class and the line where it was thrown.
- [x] **JAVA-009**: An import's `error` line shall take the class it names and every class that comes from it.

## Running

- [x] **JAVA-010**: One JVM shall serve all Java imports of a program, started in the background as `main` begins where a call to one can be reached.
- [x] **JAVA-011**: Calls to one library shall run one at a time, unless its import says `together`.
- [x] **JAVA-012**: `lidra check` shall say that nothing holds a Java library to its `access` lines, and `lidra intent` that Java libraries may reach anything.
- [x] **JAVA-013**: If an import from Java says `unsafe`, then the checker shall reject it and say why.
- [x] **JAVA-014**: When the JVM ends during a call, the call shall fail with a `JavaError`, and the next call shall get a new JVM.
- [x] **JAVA-015**: The tool shall fetch Java packages with Maven, and `packages.lock` shall hold each one that they need with its fingerprint.
- [x] **JAVA-016**: If Maven or a JDK is missing while building, then the check shall say how to install it.
- [x] **JAVA-018**: Where nothing imports a Java package that has services for other Java code to find, such as a database driver, and the program imports other Java, the check shall accept it.
- [x] **JAVA-019**: An input whose class is held shall also take a value of each class that the program has and that comes from it.
- [x] **JAVA-020**: When a package made with Kotlin has its classes for Java in another package, `lidra add` shall say which.
- [D] **JAVA-017**: The tool shall offer Kotlin's functions that suspend.

## Default inputs of Kotlin

- [x] **JAVA-021**: Where a Kotlin function or constructor has default inputs, the shape shall have those that the program gives as `options`, and leave out the others.
- [x] **JAVA-022**: When a call leaves out an input that has a default, Kotlin's own default shall be used, also where it depends on other inputs.
- [x] **JAVA-023**: The shape of a Kotlin function shall name its inputs as Kotlin's notes in the class file do.
- [x] **JAVA-024**: If those notes cannot be read, then every input shall have to be given, and `lidra check` shall say so.
