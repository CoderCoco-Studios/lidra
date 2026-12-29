# Agents specs

Design: [agents-design.md](agents-design.md). All are in phase 6.

## The tool

- [x] **AGENT-001**: When `lidra mcp` is used, the tool shall answer MCP requests on standard input and output, one JSON message on each line, until the input ends, and write nothing else to standard output.
- [x] **AGENT-002**: The tool shall list `guide`, `intent`, `check`, `test` and `run`, always in the same order, each with a description and the shape of its inputs.
- [x] **AGENT-003**: `guide`, `intent`, `check` and `test` shall give the words that the command of that name prints.
- [x] **AGENT-004**: If `check`, `test` or `run` finds problems, then the result shall be marked as an error and hold them.
- [x] **AGENT-005**: `run` shall give what the program printed, what it wrote to standard error and its exit code, and shall give the program `input` and `words`. Of what is longer than 100,000 bytes it shall give the start and say how much it left out.
- [x] **AGENT-006**: If a program is still running after its limit, 30 seconds unless given, then the tool shall stop it and say so with what it had printed.
- [x] **AGENT-007**: If a file is outside the folder that the tool was started in, also by a link, then the tool shall refuse it.
- [x] **AGENT-008**: `guide` and `intent` shall be marked as only reading, and `run` shall not.
- [x] **AGENT-009**: While a call is at work, the tool shall answer requests that call no tool, and shall stop the call and not answer it when the client takes it back.

## A program's own tools

- [x] **AGENT-020**: `agents.run(tools:, show, start:, save:)` shall answer MCP requests with the program's app, and `agents.serve(tools:)` without one, until the input ends.
- [x] **AGENT-021**: Only what is in `tools` shall be listed or can be called.
- [x] **AGENT-022**: Each tool shall have the function's name, or `name:` where given, and inputs of the function's names and types, those with a default or an `Option` not required.
- [x] **AGENT-023**: If a `Tool` holds a function value with no name, or two tools share one, then the checker shall reject it.
- [x] **AGENT-024**: The description of a tool shall be its `why`, then the words of each rule that the function `keeps` and of each rule of its input types.
- [x] **AGENT-025**: When an action is called, the program shall run it, save, and answer with `show`; if it or the saving fails, the state shall stay as it was.
- [x] **AGENT-026**: When a function whose first input is the app is called, that input shall be the state now, and shall not be listed as an input.
- [x] **AGENT-027**: If a call's inputs are missing, of another type or break a rule, then the function shall not run, and the answer shall be marked as an error and say which and why.
- [x] **AGENT-028**: When a function gives back an error, the answer shall be marked as an error and hold its words.
- [x] **AGENT-029**: When a call ends in a bug, the program shall write it to standard error, answer with a failure, and leave the state as it was.
- [x] **AGENT-030**: The result of a function shall be its value as JSON, with its shape listed. Its words shall be that JSON, or the text itself where it is a text.
- [x] **AGENT-031**: A function given only data or the app shall be marked as only reading. No other tool shall be.
- [x] **AGENT-032**: While agents are served, what the program prints shall go to standard error.
- [x] **AGENT-033**: If a tool's input or result is not data, then the checker shall reject it.
- [x] **AGENT-034**: `test asking [calls] shows [lines]` shall run `main`, send each call as an agent would, and compare the words of each answer. The program's words shall be `mcp` there.
- [x] **AGENT-035**: A program shall give its name and the words of its goal to an agent that asks what it is.

## The protocol

- [x] **AGENT-040**: The tool and a program shall answer version 2026-07-28 of the protocol, including `server/discover`, and answer a request for a version they do not have with the ones they do.
- [x] **AGENT-041**: When a client starts with `initialize`, they shall answer it and what follows as the version that both know says.
- [x] **AGENT-042**: If a line is not JSON, or names a method they do not have, then they shall answer with the protocol's error for it and carry on.
