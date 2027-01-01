---
title: Summary of the grammar
summary: The complete grammar of Lidra in one place, with every production linked to the page that specifies it.
---

This page collects every production of the language reference. It adds no rule: each
section links to the page that gives the static rules and the run-time behavior of what
it lists. [Notation](../reference/notation.md) explains how a production is read.

A name in lower case is a token. A name in CamelCase is a production. `newline` is the
end of a line, and it is written only where the grammar depends on it:
[Lines](../reference/lexical-structure.md#lines) says where a line break inside an
expression is not an end.

## Tokens

Specified in [Lexical structure](../reference/lexical-structure.md).

```grammar
name       = ( letter | "_" ) { letter | digit | "_" } .
letter     = "a" ... "z" | "A" ... "Z" .
digit      = "0" ... "9" .
upper_name = name .
lower_name = name .
word       = name | keyword .

number        = decimal_lit | hex_lit | binary_lit .
decimal_lit   = digits [ "." digits ] [ "e" [ "-" ] digits ] .
hex_lit       = "0x" hex_digit { [ "_" ] hex_digit } .
binary_lit    = "0b" binary_digit { [ "_" ] binary_digit } .
digits        = digit { [ "_" ] digit } .
hex_digit     = digit | "a" ... "f" | "A" ... "F" .
binary_digit  = "0" | "1" .

text       = short_text | long_text .
short_text = "\"" { text_char | escape | insert } "\"" .
long_text  = "\"\"\"" newline { text_char | escape | insert | newline } newline "\"\"\"" .
escape     = "\\" ( "n" | "t" | "r" | "\"" | "\\" | "{" | "}" | "u" "{" hex_digit { hex_digit } "}" ) .
insert     = "{" Expression "}" .
plain_text = text .

keyword    = "action" | "and" | "app" | "as" | "break" | "bug" | "choice" | "const"
           | "continue" | "else" | "ends" | "error" | "export" | "fail" | "fails"
           | "false" | "fn" | "for" | "goal" | "if" | "import" | "in" | "is" | "keeps"
           | "keyed" | "match" | "module" | "not" | "or" | "recursive" | "return"
           | "rule" | "state" | "test" | "to" | "together" | "true" | "try" | "type"
           | "until" | "var" | "view" | "while" | "with" .
```

A `name` is never a keyword. An `upper_name` starts with a capital letter and a
`lower_name` does not. A `plain_text` is a text with no insert. A `text_char` is any character that the rules for texts allow unescaped. Words such as `from`,
`on` and `shared` appear below in quotes although they are not keywords: each is a
`name` that the grammar reads as itself at that one position.
[Keywords and operators](../reference/keywords.md) lists them.

## Source files

Specified in [Source files](../reference/source-files.md).

```grammar
SourceFile  = ProgramFile | TestsFile | TypingsFile .
ProgramFile = ( ModuleLine | AppLine ) { ImportDecl } { Declaration } .

ModuleLine = "module" upper_name [ "in" upper_name ] [ plain_text ] newline { Reason } .

ImportDecl   = "import" ImportedName { "," ImportedName } "from" ImportSource newline .
ImportedName = name [ "as" name ] .
ImportSource = upper_name
             | "file" plain_text
             | "tests" upper_name
             | LibraryImport .

LibraryImport = lower_name plain_text [ "module" plain_text ] .

LibraryClause = "access" AccessList
              | "unsafe" plain_text
              | "together"
              | "error" ( name | plain_text ) "as" upper_name
              | "rule" lower_name plain_text
              | "test" "real" plain_text
              | DeviceLine .
AccessList    = "none" | "everything" plain_text | upper_name { "," upper_name } .
```

Each `LibraryClause` stands on a line of its own, indented under the `ImportDecl` of a
library or package. A `TypingsFile` is written by the tool and has a grammar of its own,
which [Typings files](../interop/typings.md) gives.

## Intent

Specified in [Intent declarations](../reference/intent.md).

```grammar
Reason = ( "rule" | "choice" ) lower_name plain_text newline .

Reasons = [ "goal" plain_text newline ] { Reason } .

ChoiceLine = "choice" lower_name plain_text newline .
Choices    = { ChoiceLine } .

KeepsClause = "keeps" ReasonName { "," ReasonName } .
ReasonName  = [ upper_name "." ] lower_name .
```

## Types

Specified in [Types](../reference/types.md).

```grammar
Type              = NamedType | FunctionType .
NamedType         = upper_name [ TypeArgs ] .
TypeArgs          = "<" Type { "," Type } ">" .
FunctionType      = "fn" "(" [ FunctionTypeParam { "," FunctionTypeParam } [ "," ] ] ")"
                    [ "->" Type ] [ "fails" ErrorName { "," ErrorName } ] .
FunctionTypeParam = [ "shared" ] [ lower_name ":" ] Type .
```

## Declarations

Specified in [Declarations](../reference/declarations.md).

```grammar
Declaration = [ "export" ] ( FunctionDecl | ViewDecl | ImportViewDecl | TypeDecl | ErrorDecl | ConstDecl )
            | ActionDecl | TestDecl | SpeedDecl .

FunctionDecl = [ "recursive" ] "fn" lower_name [ Generics ] "(" [ Params ] ")" [ Result ] Clauses Block .
Params       = Param { "," Param } [ "," ] .
Param        = [ "shared" ] ( lower_name | "_" ) ":" Type [ "=" Expression ] .
Result       = "->" Type .
Block        = "{" { Statement } "}" .

Generics = "<" Generic { "," Generic } ">" .
Generic  = upper_name [ ":" upper_name { "+" upper_name } ] .

Clauses        = [ FailsClause ] [ ExitsClause ] Reasons [ KeepsClause ] [ EndsClause ] [ UntestedClause ] .
Clause         = FailsClause | ExitsClause | Reason | KeepsClause | EndsClause | UntestedClause .
FailsClause    = "fails" ErrorName { "," ErrorName } .
ErrorName      = upper_name [ "." name ] .
ExitsClause    = "exits" Codes { "," Codes } .
Codes          = whole_number [ "to" whole_number ] .
EndsClause     = "ends" plain_text .
UntestedClause = "untested" plain_text .

TypeDecl = "type" upper_name [ Generics ] [ KeepsClause ] ( RecordBody | ChoiceBody | NamedBody )
         | "type" upper_name [ Generics ] newline Reasons [ KeepsClause ] ( RecordBody | ChoiceBody ) .

RecordBody = "{" { Field | Include } { TypeRule } "}" .
Field      = lower_name ":" Type [ "," ] .
Include    = "include" upper_name [ "," ] .

TypeRule = "rule" lower_name plain_text Block newline .

ChoiceBody = "=" [ "|" ] Case { "|" Case } .
Case       = upper_name [ "(" Params ")" ] .

NamedBody = ":" Type [ plain_text ] newline Choices { TypeRule } .

ErrorDecl = "error" upper_name [ "(" Params ")" ] text .

ConstDecl = "const" lower_name [ ":" Type ] "=" Expression newline Choices .
```

## Apps, actions and views

Specified in [Apps, actions and views](../reference/apps-and-views.md).

```grammar
AppLine = "app" upper_name [ "in" upper_name ] [ "on" Places ] [ plain_text ] newline
          { Reason } { StateDecl } .
Places  = Place { "," Place } .
Place   = "page" | "window" | "native" "window" | "terminal" | "phone" .

StateDecl = "state" lower_name ":" Type "=" Expression newline Choices .

ActionDecl = "action" lower_name "(" [ Params ] ")" [ Result ] Clauses Block .

ViewDecl      = "view" upper_name [ Generics ] "(" [ Params ] ")" Clauses ViewBody .
ViewBody      = "{" { StateDecl } { ActionDecl newline } { ViewStatement } "}" .
ViewStatement = ViewElement | Statement .
ViewElement   = Expression [ "keyed" Expression ] [ Block ] .

ImportViewDecl = "import" "view" upper_name "(" [ Params ] ")" "from" "file" plain_text
                 "for" upper_name newline
                 { DeviceLine } .
DeviceLine     = "device" plain_text text newline .
```

## Statements

Specified in [Statements](../reference/statements.md).

```grammar
Statement = NameStmt | Assignment | ForStmt | WhileStmt | ExprStmt .

NameStmt = ( "const" | "var" ) lower_name [ ":" Type ] "=" Expression Choices .

Assignment = Expression AssignOp Expression .
AssignOp   = "=" | "+=" | "-=" | "*=" | "/=" .

ForStmt = "for" lower_name [ "," lower_name ] "in" [ "try" ] Expression [ "keyed" Expression ] Block .

WhileStmt = "while" Expression Block .

ExprStmt = Expression .

JumpExpr = "return" [ Expression ] | "break" | "continue" .
```

## Expressions

Specified in [Expressions](../reference/expressions.md). The productions from
`ElseExpr` down to `Postfix` give the precedence of the operators, loosest first.

```grammar
Expression = TryExpr | FailExpr | BugExpr | JumpExpr
           | IfExpr | MatchExpr | WithExpr | TogetherExpr
           | ElseExpr .

ElseExpr   = LogicExpr [ "else" Expression ] .
LogicExpr  = NotExpr { "and" NotExpr } | NotExpr { "or" NotExpr } .
NotExpr    = "not" NotExpr | Comparison .
Comparison = RangeExpr [ CompareOp RangeExpr | "is" Pattern ] .
CompareOp  = "==" | "!=" | "<" | "<=" | ">" | ">=" .
RangeExpr  = Sum [ ( "to" | "until" ) Sum ] .
Sum        = Term { ( "+" | "-" ) Term } .
Term       = Unary { ( "*" | "/" ) Unary } .
Unary      = "-" Unary | Postfix .

Primary   = number | text | "true" | "false" | name
          | ParenExpr | ListLiteral | MapLiteral | FunctionValue .
ParenExpr = "(" Expression ")" .

ListLiteral = "[" [ Expression { "," Expression } [ "," ] ] "]" .
MapLiteral  = "[" ":" "]" | "[" Pair { "," Pair } [ "," ] "]" .
Pair        = Expression ":" Expression .

Postfix   = Primary { "." word | Arguments | "[" Expression "]" } .
Arguments = "(" [ Argument { "," Argument } [ "," ] ] ")" .
Argument  = [ word ":" ] [ "shared" ] Expression .

TryExpr  = "try" Expression .
FailExpr = "fail" Postfix .
BugExpr  = "bug" text .

IfExpr = "if" Expression Block [ "else" ( IfExpr | Block ) ] .

MatchExpr = "match" Expression "{" { Branch } "}" .
Branch    = Pattern [ "if" Expression ] "=>" ( Block | Statement ) .

FunctionValue = "fn" "(" [ ValueParams ] ")" Block .
ValueParams   = ValueParam { "," ValueParam } [ "," ] .
ValueParam    = [ "shared" ] lower_name [ ":" Type ] .

WithExpr = "with" lower_name "=" Expression { "," lower_name "=" Expression } Block .

TogetherExpr = "together" Block .
```

## Patterns

Specified in [Patterns](../reference/patterns.md).

```grammar
Pattern       = LonePattern { "|" LonePattern } [ "as" lower_name ] .
LonePattern   = "_" | lower_name | "true" | "false"
              | NumberPattern | RangePattern | TextPattern
              | CasePattern | ListPattern
              | "(" Pattern ")" .
NumberPattern = [ "-" ] number .
RangePattern  = NumberPattern ( "to" | "until" ) NumberPattern .
TextPattern   = text .
CasePattern   = [ upper_name "." ] name [ "(" [ FieldPattern { "," FieldPattern } [ "," ] ] ")" ] .
FieldPattern  = [ lower_name ":" ] Pattern .
ListPattern   = "[" [ Pattern { "," Pattern } ] [ "," ] [ RestPattern [ "," ] ] "]" .
RestPattern   = ".." ( lower_name | "_" ) .
```

## Tests

Specified in [Test declarations](../reference/tests.md).

```grammar
TestDecl = "test" [ ReasonName ":" ] [ Skipped ] Claim
         | "test" ReasonName Skipped Claim
         | "test" lower_name Block .
Skipped  = "skipped" text [ ":" ] .
Claim    = FailsClaim | ExitsClaim | AfterClaim | TypingClaim | AskingClaim | DoingClaim
         | ForAnyClaim | Block | Expression .

FailsClaim = Expression "fails" ErrorName [ Arguments ] .

ExitsClaim = Expression "exits" whole_number .

AfterClaim = "after" ListLiteral Expression .

TypingClaim = "typing" ListLiteral "shows" Expression .

AskingClaim = "asking" ListLiteral "shows" Expression .

DoingClaim = "doing" Expression "shows" Expression .

ForAnyClaim = "for" "any" AnyName { "," AnyName } Block .
AnyName     = lower_name ( ":" Type [ "in" Expression ] | "in" Expression ) .

SpeedDecl = "speed" plain_text Block .

TestsFile   = "tests" "for" upper_name newline { TestsImport } { TestsItem } .
TestsImport = "import" ImportedName { "," ImportedName } "from" ( "tests" upper_name | upper_name ) newline .
TestsItem   = [ "export" ] ( MockDecl | TestFnDecl )
            | FunctionDecl | TypeDecl | ErrorDecl | ConstDecl | TestDecl | SpeedDecl .

TestFnDecl = "test" "fn" lower_name [ Generics ] "(" [ Params ] ")" [ Result ] Clauses Block .

MockDecl    = "mock" upper_name MockTarget "{" { StateDecl } { MockAction newline } "}" .
MockTarget  = "at" plain_text [ "like" plain_text ]
            | "for" LibraryName .
LibraryName = lower_name plain_text [ "module" plain_text ] .
MockAction  = "action" [ upper_name "." ] lower_name "(" [ Params ] ")" [ Result ] Clauses Block .

StepStmt = "step" text Block .
SwapStmt = "swap" lower_name "with" Expression text
         | "swap" LibraryName "with" Expression .
```

In a block of a test in a tests file, a `Statement` can also be a `StepStmt` or a
`SwapStmt`.

## What the grammar does not say

The grammar accepts more than the language does. The rest is in static rules, and these
are the ones that most often matter when you read a production.

- Layout. One statement stands on a line, an opening brace stands on the line of what it
  opens, and `lidra check` writes every file in the standard layout
  ([Lexical structure](../reference/lexical-structure.md#the-standard-layout)).
- Which expressions can start where. `try`, `fail`, `bug`, `if`, `match`, `with`,
  `together`, `return`, `break` and `continue` start a value or stand in parentheses, and
  are refused as the right side of an operator
  ([Expressions](../reference/expressions.md#overview)).
- Chains. `and` and `or` are not mixed without parentheses, and comparisons are not
  chained ([Expressions](../reference/expressions.md#operator-precedence)).
- What a statement may be. An expression statement gives nothing, or is the last line of
  its block ([Statements](../reference/statements.md#expression-statements)).
- The case of names. Types, modules, cases and views start with a capital, and
  everything else does not ([Names and scopes](../reference/names-and-scopes.md#the-case-of-a-name)).
- Where a declaration may stand. Actions stand in an app, a view or a mock, state stands
  under the app line or at the start of a view, and a tests file holds no reasons
  ([Apps, actions and views](../reference/apps-and-views.md),
  [Test declarations](../reference/tests.md#tests-files)).

## See also

- [Notation](../reference/notation.md)
- [Lexical structure](../reference/lexical-structure.md)
- [Keywords and operators](../reference/keywords.md)
- [Glossary](../reference/glossary.md)
- [About the language reference](../reference/introduction.md)
