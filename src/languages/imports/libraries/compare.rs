//! Compares a program's imports with each other and with its packages.

use super::*;

/// Has the packages that name a type of another package all go by one: that package's
/// own where the program imports from it, and else the first that names it.
// @spec GO-015
pub(super) fn share_types(trees: &mut [tree::File]) {
    let declares = |item: &tree::Item, name: &str| matches!(&item.kind, tree::ItemKind::Type(def) if def.name.text == name);
    for tree in trees.iter_mut().filter(|tree| !tree.foreign.is_empty()) {
        tree.items.append(&mut tree.aside);
        tree.imports.retain(|import| !matches!(import.from, From::Library { .. }));
    }
    for at in 0..trees.len() {
        for (name, from) in trees[at].foreign.clone() {
            let has = |tree: &tree::File, own: bool| tree.library.as_ref().is_some_and(|library| ["go", "java"].contains(&library.language.as_str()) && own == (library.name == from)) && tree.renamed.is_none() && (own || tree.foreign.contains(&(name.clone(), from.clone()))) && tree.items.iter().chain(&tree.aside).any(|item| declares(item, &name));
            let Some(home) = trees.iter().position(|tree| has(tree, true)).or_else(|| trees.iter().position(|tree| has(tree, false))).filter(|home| *home != at) else { continue };
            let on = |item: &tree::Item| match &item.kind {
                tree::ItemKind::Function(function) => {
                    let on = matches!(&function.on, Some((tree::TypeRef { kind: tree::TypeRefKind::Named { name: on, .. }, .. }, _)) if *on == name);
                    (on || function.of.as_ref().is_some_and(|(of, _)| *of == name)).then(|| function.name.text.clone())
                }
                _ => None,
            };
            let known: Vec<String> = trees[home].items.iter().filter_map(on).collect();
            let library = trees[home].library.clone().expect("only a library is a home");
            let (aside, items) = std::mem::take(&mut trees[at].items).into_iter().partition(|item| declares(item, &name) || on(item).is_some_and(|own| known.contains(&own)));
            trees[at].items = items;
            trees[at].aside.extend::<Vec<tree::Item>>(aside);
            let none = Span::default();
            let named = |text: &str| tree::Name { text: text.into(), span: none };
            trees[at].imports.push(tree::Import { span: none, names: vec![(named(&name), None)], from: From::Library { library, language: none, named: none, goal: named(""), says: vec![] } });
        }
    }
}

/// Makes a library's functions anew for each import that gives its errors other names.
// @spec ERR-042
pub(super) fn rename_errors(files: &mut Files, trees: &mut Vec<tree::File>, libraries: &Libraries, problems: &mut Vec<Problem>) {
    share_types(trees);
    let mut made = Vec::new();
    for (importer, tree) in trees.iter().enumerate() {
        for (library, typings) in &libraries.all {
            let of = tree.imports.iter().filter_map(|import| match &import.from {
                From::Library { library: known, says, .. } if known == library => Some(says),
                _ => None,
            });
            let mut errors = Vec::new();
            for says in of.flatten() {
                let SaysKind::Error { theirs, ours } = &says.kind else { continue };
                let known = |tree: &tree::File| {
                    tree.items.iter().find_map(|item| match &item.kind {
                        tree::ItemKind::Error(error) if error.name.text == ours.text => Some(error.fields.iter().map(|field| field.name.text.clone()).collect::<Vec<_>>()),
                        _ => None,
                    })
                };
                let modules = tree.imports.iter().filter_map(|import| if let From::Module(name) = &import.from { Some(name) } else { None });
                let others = modules.filter_map(|name| trees.iter().find(|other| other.package == tree.package && other.module.as_ref().is_some_and(|module| module.name.text == name.text)));
                // The checker reports one that is not there.
                let fields = std::iter::once(tree).chain(others).chain(std::iter::once(&trees[0])).find_map(known).unwrap_or_default();
                errors.push(reader::Renaming { theirs: theirs.clone(), ours: ours.clone(), fields });
            }
            if !errors.is_empty() {
                made.push((importer, library.clone(), *typings, errors));
            }
        }
    }
    for (importer, library, typings, errors) in made {
        let file = &files.0[typings];
        let copy = File::new(file.name.clone(), file.text.clone());
        let (mut read, _) = reader::typings(&copy.text, files.0.len(), &library);
        read.errors = errors.clone();
        (read.mocked, read.on_page) = (is_mocked(trees, &library), is_on_page(trees, &library));
        read.direct = how(trees, &library).0;
        let renamed = tree::Renamed { typings, importer, errors: errors.into_iter().map(|error| error.ours).collect() };
        let (mut tree, wrong) = read.tree(&library, Some(renamed));
        tree.forms = trees[typings].forms.clone();
        files.0.push(copy);
        trees.push(tree);
        problems.extend(wrong);
    }
}

/// Compares the imports with each other and with the packages.
pub(super) fn check_imports(folder: &Path, imports: &[Import], packages: &Packages, problems: &mut Vec<Problem>) {
    let mut first: Vec<(usize, &Library, String)> = Vec::new();
    for import in imports {
        let (language, name) = (&import.library.language, &import.library.name);
        if !packages::is_language(language) {
            problems.push(Problem::new(import.language, packages::no_language(language)));
            continue;
        }
        let package = packages::package_in(packages, language, name);
        if !packages::is_standard(language, name) && !packages.packages.iter().any(|known| known.language == *language && known.name == package) {
            let hint = if language == "js" && folder.join(name).is_file() {
                format!("try: from js \"./{name}\", since {name} is a file beside this one")
            } else {
                format!("try: lidra add {language} {package}{}", if language == "c" { " from system" } else { "" })
            };
            problems.push(Problem::new(import.span, format!("{package} is not in packages.lid")).note(hint));
        }
        // @spec CLIB-021
        if language == "js" && packages::is_js_file(name) && packages::within(Path::new(""), name).is_none() {
            problems.push(Problem::new(import.span, format!("{name} is outside the program's folder")));
        } else if packages::is_beside(language, name) && !folder.join(name).exists() {
            problems.push(Problem::new(import.span, format!("there is no file {name} beside this one")));
        }
        let mut access = "nothing about access".to_string();
        let mut place = "";
        // @spec WEBJS-031
        let kinds: Vec<&tree::Name> = import.says.iter().flat_map(|says| if let SaysKind::Access(kinds) = &says.kind { &kinds[..] } else { &[] }).collect();
        match kinds.iter().find(|kind| kind.text == BROWSER) {
            None if language == "js" && name.starts_with(packages::BROWSER) => problems.push(Problem::new(import.span, format!("{name} is the page's own, so its import needs access {BROWSER}")).note(format!("try: access {BROWSER}"))),
            Some(kind) if language != "js" => problems.push(Problem::new(kind.span, format!("only JavaScript runs on the page, and {name} is {}", packages::language_name(language)))),
            Some(kind) if name.starts_with("node:") => problems.push(Problem::new(kind.span, format!("{name} is Node's own, and the page does not have it"))),
            Some(kind) if kinds.len() > 1 => problems.push(Problem::new(kind.span, format!("what runs on the page may reach all of it and the network, so access {BROWSER} says it all"))),
            _ => {}
        }
        for says in import.says {
            match &says.kind {
                // @spec LIB-007
                SaysKind::Unsafe(why) if packages::runtime_of(language).is_none() => {
                    place = " and unsafe";
                    // @spec LIB-006
                    if why.is_empty() {
                        problems.push(Problem::new(why.span, "unsafe does not say why"));
                    }
                }
                SaysKind::Together if language == "js" => problems.push(Problem::new(says.span, "JavaScript does several calls at once by itself, so together says nothing here")),
                // @spec JAVA-013
                SaysKind::Unsafe(_) if language == "java" => problems.push(Problem::new(says.span, "Java runs beside the program, so its import cannot be unsafe. Inside, it would take over the program's signals and part of its memory for good")),
                SaysKind::Unsafe(_) if language == "python" => problems.push(Problem::new(says.span, "Python runs beside the program, so its import cannot be unsafe")),
                SaysKind::Unsafe(_) => problems.push(Problem::new(says.span, "JavaScript runs in Node, beside the program, so its import cannot be unsafe")),
                SaysKind::Access(kinds) => access = format!("access {}", kinds.iter().map(|kind| kind.text.as_str()).collect::<Vec<_>>().join(", ")),
                SaysKind::TestReal(why) if why.is_empty() => problems.push(Problem::new(why.span, "test real does not say why")),
                SaysKind::AccessNone => access = "access none".into(),
                SaysKind::AccessEverything(why) => {
                    access = "access everything".into();
                    if why.is_empty() {
                        problems.push(Problem::new(why.span, "access everything does not say why"));
                    }
                }
                _ => {}
            }
        }
        access += place;
        // @spec IMP-015
        match first.iter().find(|(package, known, _)| *package == import.package && *known == import.library) {
            Some((_, _, says)) if *says != access => problems.push(Problem::new(import.span, format!("another import of {name} says {says}, and a library runs in one place, so all of its imports say the same"))),
            Some(_) => {}
            None => first.push((import.package, import.library, access)),
        }
    }
}

/// A library's name for a sentence: a package's own file without the folders before it.
pub(super) fn helper_of(program: &Path, library: &Library) -> PathBuf {
    let mut name = program.with_extension("").into_os_string();
    name.push(format!(".{}", beside(library)));
    name.into()
}

pub(super) fn shown(library: &Library) -> &str {
    if Path::new(&library.name).is_absolute() { library.name.rsplit(['/', '\\']).next().unwrap_or(&library.name) } else { &library.name }
}

/// The reason that an import gives for all that it allows, in quotes.
pub(super) fn reason(says: &[tree::Says]) -> String {
    let why = says.iter().find_map(|says| if let SaysKind::AccessEverything(why) | SaysKind::Unsafe(why) = &says.kind { why.plain() } else { None });
    format!("\"{}\"", why.unwrap_or_else(|| "why".into()))
}

pub(super) fn nobody_imports(package: &packages::Package) -> Problem {
    Problem::new(package.span, format!("nothing imports {}", package.name)).note(format!("try: lidra remove {} {}", package.language, package.name))
}

/// The packages that this program has and does not import.
// @spec IMP-047
pub(super) fn unused<'p>(folder: &Path, imports: &[Import], packages: &'p Packages, program: Option<&str>) -> Vec<&'p packages::Package> {
    // Another program in the folder may use the others.
    if program != Some(packages.program.as_str()) {
        return vec![];
    }
    let is_used = |package: &&packages::Package| {
        let used = |import: &Import| {
            let own = package.name.replace('-', "_");
            let text = || fs::read_to_string(folder.join(&import.library.name)).unwrap_or_default();
            if package.language == "go" {
                return modules::is_file(&import.library.name) && text().contains(&format!("\"{}", package.name));
            }
            // Java's classes have names that say nothing of their package.
            if package.language == "java" {
                return java::is_file(&import.library.name);
            }
            if package.language == "js" {
                let named = |code: &Vec<u8>| {
                    let code = String::from_utf8_lossy(code);
                    ['"', '\''].iter().any(|quote| code.contains(&format!("{quote}{}{quote}", package.name)) || code.contains(&format!("{quote}{}/", package.name)))
                };
                return packages::is_js_file(&import.library.name) && packages::js_files(folder, &[&import.library.name]).values().any(named);
            }
            packages::is_beside(&package.language, &import.library.name) && text().split(|letter: char| !letter.is_alphanumeric() && letter != '_').any(|word| word == own)
        };
        imports.iter().any(|import| import.library.language == package.language && (packages::package_in(packages, &package.language, &import.library.name) == package.name || used(import)))
    };
    packages.packages.iter().filter(|package| package.language != LIDRA && !is_used(package)).collect()
}
