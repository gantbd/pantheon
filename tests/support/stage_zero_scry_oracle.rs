use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, BTreeSet};
use std::time::Instant;

pub const SCHEMA_CONTRACT: &str = "scry-typed-ir-oracle-v1";
pub const DIGEST_CONTRACT: &str = "framed-obligation-sha256-v1";
pub const OBSERVATION_CONTRACT: &str = "stage-zero-oracle-observation-v1";
pub const SCHEMA_SHA256: &str =
    "sha256:9bd17b4b0451ec43578f8e2685f5c36dd778c90086a61ab6749420c0f88531e4";

// The canonical sovereign-effect fixture is intentionally prose-rich and currently
// remains below 96 KiB. Keep a finite power-of-two envelope with headroom while
// retaining the independent structural, string, state, transition, and obligation
// bounds below.
const MAX_FIXTURE_BYTES: usize = 131_072;
const MAX_DEPTH: usize = 32;
const MAX_ATOMS_AND_STRINGS: usize = 4_096;
const MAX_STRING_BYTES: usize = 8_192;
const MAX_STATES: usize = 16;
const MAX_EVENTS: usize = 32;
const MAX_TRANSITIONS: usize = 32;
const MAX_POSTCONDITIONS: usize = 16;
const MAX_OBLIGATIONS: usize = 128;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum OracleMutationAxis {
    None,
    FixtureIdentity,
    Source,
    Destination,
    Event,
    Rung,
    ObligationKind,
    Expression,
    Digest,
    MissingEdge,
    ExtraEdge,
    TerminalEdge,
    Controller,
    Adapter,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum OracleErrorClass {
    ResourceLimit,
    Syntax,
    Schema,
    Reference,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum OracleOutcome {
    Derived,
    Refused,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct OracleObservation {
    pub contract: &'static str,
    pub schema_contract: &'static str,
    pub digest_contract: &'static str,
    pub fixture_sha256: [u8; 32],
    pub outcome: OracleOutcome,
    pub mutation_axis: OracleMutationAxis,
    pub states: usize,
    pub transitions: usize,
    pub obligations: usize,
    pub duration_nanos: u64,
    pub resource_error: bool,
    pub saturation: bool,
    pub error_class: Option<OracleErrorClass>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum OracleError {
    FixtureTooLarge,
    InvalidUtf8,
    InvalidSyntax,
    InvalidEscape,
    UnterminatedString,
    UnterminatedList,
    UnsupportedAtom,
    TrailingInput,
    DepthLimit,
    ValueLimit,
    StringLimit,
    InvalidActor,
    InvalidSection,
    DuplicateValue,
    MissingValue,
    InvalidReference,
    StateLimit,
    EventLimit,
    TransitionLimit,
    PostconditionLimit,
    ObligationLimit,
    InvalidRung,
    DuplicateDestination,
}

impl OracleError {
    pub const fn class(self) -> OracleErrorClass {
        match self {
            Self::FixtureTooLarge
            | Self::DepthLimit
            | Self::ValueLimit
            | Self::StringLimit
            | Self::StateLimit
            | Self::EventLimit
            | Self::TransitionLimit
            | Self::PostconditionLimit
            | Self::ObligationLimit => OracleErrorClass::ResourceLimit,
            Self::InvalidUtf8
            | Self::InvalidSyntax
            | Self::InvalidEscape
            | Self::UnterminatedString
            | Self::UnterminatedList
            | Self::UnsupportedAtom
            | Self::TrailingInput => OracleErrorClass::Syntax,
            Self::InvalidReference => OracleErrorClass::Reference,
            _ => OracleErrorClass::Schema,
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
enum Value {
    Atom(String),
    Text(String),
    List(Vec<Value>),
}

struct Parser<'a> {
    bytes: &'a [u8],
    position: usize,
    values: usize,
}

impl<'a> Parser<'a> {
    fn new(bytes: &'a [u8]) -> Self {
        Self {
            bytes,
            position: 0,
            values: 0,
        }
    }

    fn document(&mut self) -> Result<Value, OracleError> {
        self.whitespace()?;
        let value = self.value(1)?;
        self.whitespace()?;
        if self.position != self.bytes.len() {
            return Err(OracleError::TrailingInput);
        }
        Ok(value)
    }

    fn value(&mut self, depth: usize) -> Result<Value, OracleError> {
        if depth > MAX_DEPTH {
            return Err(OracleError::DepthLimit);
        }
        match self.bytes.get(self.position).copied() {
            Some(b'(') => self.list(depth),
            Some(b'"') => self.text(),
            Some(_) => self.atom(),
            None => Err(OracleError::InvalidSyntax),
        }
    }

    fn list(&mut self, depth: usize) -> Result<Value, OracleError> {
        self.advance()?;
        let mut values = Vec::new();
        loop {
            let before_whitespace = self.position;
            self.whitespace()?;
            let separated = self.position > before_whitespace;
            match self.bytes.get(self.position).copied() {
                Some(b')') => {
                    self.advance()?;
                    return Ok(Value::List(values));
                }
                Some(_) if values.is_empty() || separated => {
                    let nested = depth.checked_add(1).ok_or(OracleError::DepthLimit)?;
                    values.push(self.value(nested)?);
                }
                Some(_) => return Err(OracleError::InvalidSyntax),
                None => return Err(OracleError::UnterminatedList),
            }
        }
    }

    fn text(&mut self) -> Result<Value, OracleError> {
        self.advance()?;
        let mut decoded = Vec::new();
        loop {
            let byte = *self
                .bytes
                .get(self.position)
                .ok_or(OracleError::UnterminatedString)?;
            self.advance()?;
            match byte {
                b'"' => break,
                b'\\' => {
                    let escaped = *self
                        .bytes
                        .get(self.position)
                        .ok_or(OracleError::InvalidEscape)?;
                    self.advance()?;
                    let decoded_byte = match escaped {
                        b'\\' => b'\\',
                        b'"' => b'"',
                        b'n' => b'\n',
                        b'r' => b'\r',
                        b't' => b'\t',
                        b'b' => 8,
                        _ => return Err(OracleError::InvalidEscape),
                    };
                    push_decoded(&mut decoded, decoded_byte)?;
                }
                0..=31 | 127 => return Err(OracleError::InvalidSyntax),
                _ => push_decoded(&mut decoded, byte)?,
            }
        }
        self.count_value()?;
        let text = String::from_utf8(decoded).map_err(|_| OracleError::InvalidUtf8)?;
        Ok(Value::Text(text))
    }

    fn atom(&mut self) -> Result<Value, OracleError> {
        let start = self.position;
        while let Some(byte) = self.bytes.get(self.position).copied() {
            if whitespace(byte) || matches!(byte, b'(' | b')' | b'"') {
                break;
            }
            if !byte.is_ascii_alphanumeric()
                && !matches!(byte, b'_' | b'-' | b'.' | b':' | b'/' | b'+' | b'?')
            {
                return Err(OracleError::UnsupportedAtom);
            }
            self.advance()?;
        }
        if self.position == start {
            return Err(OracleError::InvalidSyntax);
        }
        self.count_value()?;
        let atom = std::str::from_utf8(&self.bytes[start..self.position])
            .map_err(|_| OracleError::InvalidUtf8)?;
        if atom == "." {
            return Err(OracleError::UnsupportedAtom);
        }
        Ok(Value::Atom(atom.to_owned()))
    }

    fn whitespace(&mut self) -> Result<(), OracleError> {
        while self
            .bytes
            .get(self.position)
            .copied()
            .is_some_and(whitespace)
        {
            self.advance()?;
        }
        Ok(())
    }

    fn count_value(&mut self) -> Result<(), OracleError> {
        self.values = self.values.checked_add(1).ok_or(OracleError::ValueLimit)?;
        if self.values > MAX_ATOMS_AND_STRINGS {
            return Err(OracleError::ValueLimit);
        }
        Ok(())
    }

    fn advance(&mut self) -> Result<(), OracleError> {
        self.position = self
            .position
            .checked_add(1)
            .ok_or(OracleError::FixtureTooLarge)?;
        Ok(())
    }
}

fn push_decoded(decoded: &mut Vec<u8>, byte: u8) -> Result<(), OracleError> {
    let next = decoded
        .len()
        .checked_add(1)
        .ok_or(OracleError::StringLimit)?;
    if next > MAX_STRING_BYTES {
        return Err(OracleError::StringLimit);
    }
    decoded.push(byte);
    Ok(())
}

const fn whitespace(byte: u8) -> bool {
    matches!(byte, b' ' | b'\t' | b'\r' | b'\n')
}

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum OracleRung {
    Choose,
    Compelled,
}

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum OracleObligationKind {
    Precondition,
    Postcondition,
}

impl OracleObligationKind {
    const fn label(self) -> &'static str {
        match self {
            Self::Precondition => "precondition",
            Self::Postcondition => "postcondition",
        }
    }
}

#[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub struct OracleObligation {
    pub machine: String,
    pub from: String,
    pub to: String,
    pub signal: String,
    pub kind: OracleObligationKind,
    pub digest: String,
    pub expression: String,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct OracleEdge {
    pub source: String,
    pub destination: String,
    pub signal: String,
    pub rung: OracleRung,
    pub obligations: Vec<OracleObligation>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct OracleActor {
    pub machine: String,
    pub states: Vec<String>,
    pub initial: String,
    pub events: Vec<String>,
    pub rungs: BTreeMap<String, OracleRung>,
    pub postconditions: BTreeMap<String, Vec<String>>,
    transitions: Vec<OracleTransition>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct OracleTransition {
    source: String,
    destination: String,
    signal: String,
    precondition: String,
}

pub struct OracleAttempt {
    pub result: Result<OracleActor, OracleError>,
    pub observation: OracleObservation,
}

pub fn derive(input: &[u8], mutation_axis: OracleMutationAxis) -> OracleAttempt {
    let started = Instant::now();
    let fixture_sha256 = sha256_bytes(input);
    let mut parser = Parser::new(input);
    let parsed = if input.len() > MAX_FIXTURE_BYTES {
        Err(OracleError::FixtureTooLarge)
    } else if std::str::from_utf8(input).is_err() {
        Err(OracleError::InvalidUtf8)
    } else if input.contains(&0) {
        Err(OracleError::InvalidSyntax)
    } else {
        parser.document().and_then(parse_actor)
    };
    let (result, states, transitions, obligations) = match parsed {
        Ok(actor) => match actor.edges() {
            Ok(edges) => {
                let states = actor.states.len();
                let transitions = actor.transitions.len();
                match checked_obligation_count(&edges) {
                    Ok(obligations) => (Ok(actor), states, transitions, obligations),
                    Err(error) => (Err(error), 0, 0, 0),
                }
            }
            Err(error) => (Err(error), 0, 0, 0),
        },
        Err(error) => (Err(error), 0, 0, 0),
    };
    let error_class = result.as_ref().err().copied().map(OracleError::class);
    let resource_error = error_class == Some(OracleErrorClass::ResourceLimit);
    let duration_nanos = u64::try_from(started.elapsed().as_nanos()).unwrap_or(u64::MAX);
    OracleAttempt {
        observation: OracleObservation {
            contract: OBSERVATION_CONTRACT,
            schema_contract: SCHEMA_CONTRACT,
            digest_contract: DIGEST_CONTRACT,
            fixture_sha256,
            outcome: if result.is_ok() {
                OracleOutcome::Derived
            } else {
                OracleOutcome::Refused
            },
            mutation_axis,
            states,
            transitions,
            obligations,
            duration_nanos,
            resource_error,
            saturation: resource_error,
            error_class,
        },
        result,
    }
}

impl OracleActor {
    pub fn edges(&self) -> Result<Vec<OracleEdge>, OracleError> {
        let mut edges = Vec::with_capacity(self.transitions.len());
        let mut total_obligations = 0usize;
        for selected in &self.transitions {
            let mut obligations = Vec::new();
            for transition in self
                .transitions
                .iter()
                .filter(|transition| transition.source == selected.source)
            {
                ensure_obligation_capacity(total_obligations, obligations.len())?;
                obligations.push(obligation(
                    &self.machine,
                    transition,
                    OracleObligationKind::Precondition,
                    &transition.precondition,
                )?);
            }
            for expression in self
                .postconditions
                .get(&selected.destination)
                .ok_or(OracleError::MissingValue)?
            {
                ensure_obligation_capacity(total_obligations, obligations.len())?;
                obligations.push(obligation(
                    &self.machine,
                    selected,
                    OracleObligationKind::Postcondition,
                    expression,
                )?);
            }
            total_obligations = total_obligations
                .checked_add(obligations.len())
                .ok_or(OracleError::ObligationLimit)?;
            if total_obligations > MAX_OBLIGATIONS {
                return Err(OracleError::ObligationLimit);
            }
            edges.push(OracleEdge {
                source: upper_camel(&selected.source)?,
                destination: upper_camel(&selected.destination)?,
                signal: upper_camel(&selected.signal)?,
                rung: *self
                    .rungs
                    .get(&selected.source)
                    .ok_or(OracleError::MissingValue)?,
                obligations,
            });
        }
        Ok(edges)
    }

    pub fn terminal_states(&self) -> Vec<String> {
        self.states
            .iter()
            .filter(|state| {
                !self
                    .transitions
                    .iter()
                    .any(|transition| transition.source == **state)
            })
            .map(|state| upper_camel(state).expect("validated state"))
            .collect()
    }
}

impl OracleObligation {
    pub fn recompute_digest(&self) -> String {
        obligation_digest(&[
            &self.machine,
            &to_kebab(&self.from),
            &to_kebab(&self.to),
            &to_kebab(&self.signal),
            self.kind.label(),
            &self.expression,
        ])
    }
}

fn parse_actor(root: Value) -> Result<OracleActor, OracleError> {
    let root = list(root)?;
    if root.len() != 11 || atom(&root[0])? != "actor" {
        return Err(OracleError::InvalidActor);
    }
    let machine = atom(&root[1])?.to_owned();
    let expected = [
        "states",
        "initial",
        "events",
        "compass",
        "narrative",
        "rune-source",
        "rungs",
        "postconditions",
        "transitions",
    ];
    for (section, expected_head) in root[2..].iter().zip(expected) {
        if head(section)? != expected_head {
            return Err(OracleError::InvalidSection);
        }
    }

    let states = parse_states(&root[2])?;
    let initial = exact_atom_clause(&root[3], "initial")?;
    let events = parse_events(&root[4])?;
    validate_compass(&root[5])?;
    validate_narrative(&root[6])?;
    if list_ref(&root[7])?.len() != 2 {
        return Err(OracleError::InvalidSection);
    }
    let rungs = parse_rungs(&root[8])?;
    let postconditions = parse_postconditions(&root[9])?;
    let transitions = parse_transitions(&root[10])?;

    validate_actor(
        &states,
        &initial,
        &events,
        &rungs,
        &postconditions,
        &transitions,
    )?;
    Ok(OracleActor {
        machine,
        states,
        initial,
        events,
        rungs,
        postconditions,
        transitions,
    })
}

fn parse_states(section: &Value) -> Result<Vec<String>, OracleError> {
    let section = list_ref(section)?;
    if section.len() < 2 {
        return Err(OracleError::MissingValue);
    }
    if section
        .len()
        .checked_sub(1)
        .ok_or(OracleError::MissingValue)?
        > MAX_STATES
    {
        return Err(OracleError::StateLimit);
    }
    unique_atoms(&section[1..])
}

fn parse_events(section: &Value) -> Result<Vec<String>, OracleError> {
    let section = list_ref(section)?;
    if section.len() < 2 {
        return Err(OracleError::MissingValue);
    }
    if section
        .len()
        .checked_sub(1)
        .ok_or(OracleError::MissingValue)?
        > MAX_EVENTS
    {
        return Err(OracleError::EventLimit);
    }
    let mut events = Vec::new();
    for value in &section[1..] {
        let clause = list_ref(value)?;
        if clause.len() != 2 || atom(&clause[0])? != "event" {
            return Err(OracleError::InvalidSection);
        }
        events.push(atom(&clause[1])?.to_owned());
    }
    ensure_unique(&events)?;
    Ok(events)
}

fn validate_compass(section: &Value) -> Result<(), OracleError> {
    let section = list_ref(section)?;
    if section.len() != 4 {
        return Err(OracleError::InvalidSection);
    }
    let intent = list_ref(&section[1])?;
    let values = list_ref(&section[2])?;
    let outcomes = list_ref(&section[3])?;
    if intent.len() != 2
        || atom(&intent[0])? != "intent"
        || !matches!(intent[1], Value::Text(_))
        || values.len() < 2
        || atom(&values[0])? != "values"
        || values[1..].iter().any(|value| atom(value).is_err())
        || outcomes.len() < 2
        || atom(&outcomes[0])? != "outcomes"
        || outcomes[1..]
            .iter()
            .any(|value| !matches!(value, Value::Text(_)))
    {
        return Err(OracleError::InvalidSection);
    }
    Ok(())
}

fn validate_narrative(section: &Value) -> Result<(), OracleError> {
    let section = list_ref(section)?;
    let expected = [
        "who", "what", "when", "where", "why", "how", "extent", "examples",
    ];
    if section.len()
        != expected
            .len()
            .checked_add(1)
            .ok_or(OracleError::InvalidSection)?
    {
        return Err(OracleError::InvalidSection);
    }
    for (clause, expected_head) in section[1..].iter().zip(expected) {
        let clause = list_ref(clause)?;
        if clause.len() < 2 || atom(&clause[0])? != expected_head {
            return Err(OracleError::InvalidSection);
        }
        for value in &clause[1..] {
            if !matches!(value, Value::Atom(_) | Value::Text(_)) {
                return Err(OracleError::InvalidSection);
            }
        }
    }
    Ok(())
}

fn parse_rungs(section: &Value) -> Result<BTreeMap<String, OracleRung>, OracleError> {
    let mut rungs = BTreeMap::new();
    for value in &list_ref(section)?[1..] {
        let clause = list_ref(value)?;
        if clause.len() != 3 || atom(&clause[0])? != "rung" {
            return Err(OracleError::InvalidRung);
        }
        let state = atom(&clause[1])?.to_owned();
        let rung = match atom(&clause[2])? {
            "choose" => OracleRung::Choose,
            "compelled" => OracleRung::Compelled,
            _ => return Err(OracleError::InvalidRung),
        };
        if rungs.insert(state, rung).is_some() {
            return Err(OracleError::DuplicateValue);
        }
    }
    Ok(rungs)
}

fn parse_postconditions(section: &Value) -> Result<BTreeMap<String, Vec<String>>, OracleError> {
    let section = list_ref(section)?;
    if section.len() < 2 {
        return Err(OracleError::MissingValue);
    }
    if section
        .len()
        .checked_sub(1)
        .ok_or(OracleError::MissingValue)?
        > MAX_POSTCONDITIONS
    {
        return Err(OracleError::PostconditionLimit);
    }
    let mut postconditions = BTreeMap::new();
    for value in &section[1..] {
        let clause = list_ref(value)?;
        if clause.len() != 3 || atom(&clause[0])? != "postcondition" {
            return Err(OracleError::InvalidSection);
        }
        let state_clause = list_ref(&clause[1])?;
        let outcomes = list_ref(&clause[2])?;
        if state_clause.len() != 2 || atom(&state_clause[0])? != "state" || outcomes.is_empty() {
            return Err(OracleError::InvalidSection);
        }
        let state = atom(&state_clause[1])?.to_owned();
        let values = outcomes
            .iter()
            .map(text)
            .map(|result| result.map(str::to_owned))
            .collect::<Result<Vec<_>, _>>()?;
        if postconditions.insert(state, values).is_some() {
            return Err(OracleError::DuplicateValue);
        }
    }
    Ok(postconditions)
}

fn parse_transitions(section: &Value) -> Result<Vec<OracleTransition>, OracleError> {
    let section = list_ref(section)?;
    if section.len() < 2 {
        return Err(OracleError::MissingValue);
    }
    if section
        .len()
        .checked_sub(1)
        .ok_or(OracleError::MissingValue)?
        > MAX_TRANSITIONS
    {
        return Err(OracleError::TransitionLimit);
    }
    let mut transitions = Vec::new();
    for value in &section[1..] {
        let clause = list_ref(value)?;
        if clause.len() != 5 || atom(&clause[0])? != "transition" {
            return Err(OracleError::InvalidSection);
        }
        transitions.push(OracleTransition {
            source: exact_atom_clause(&clause[1], "from")?,
            destination: exact_atom_clause(&clause[2], "to")?,
            signal: exact_atom_clause(&clause[3], "on")?,
            precondition: exact_text_clause(&clause[4], "precondition")?,
        });
    }
    let unique: BTreeSet<_> = transitions
        .iter()
        .map(|transition| {
            (
                transition.source.as_str(),
                transition.destination.as_str(),
                transition.signal.as_str(),
            )
        })
        .collect();
    if unique.len() != transitions.len() {
        return Err(OracleError::DuplicateValue);
    }
    Ok(transitions)
}

fn validate_actor(
    states: &[String],
    initial: &str,
    events: &[String],
    rungs: &BTreeMap<String, OracleRung>,
    postconditions: &BTreeMap<String, Vec<String>>,
    transitions: &[OracleTransition],
) -> Result<(), OracleError> {
    let state_set: BTreeSet<_> = states.iter().map(String::as_str).collect();
    let event_set: BTreeSet<_> = events.iter().map(String::as_str).collect();
    if !state_set.contains(initial)
        || postconditions.len() != states.len()
        || postconditions
            .keys()
            .any(|state| !state_set.contains(state.as_str()))
    {
        return Err(OracleError::InvalidReference);
    }
    let transition_events: BTreeSet<_> = transitions
        .iter()
        .map(|transition| transition.signal.as_str())
        .collect();
    if transition_events != event_set {
        return Err(OracleError::InvalidReference);
    }
    for transition in transitions {
        if !state_set.contains(transition.source.as_str())
            || !state_set.contains(transition.destination.as_str())
            || !event_set.contains(transition.signal.as_str())
        {
            return Err(OracleError::InvalidReference);
        }
    }
    for state in states {
        let outgoing: Vec<_> = transitions
            .iter()
            .filter(|transition| transition.source == *state)
            .collect();
        match (outgoing.is_empty(), rungs.get(state)) {
            (true, None) => {}
            (false, Some(OracleRung::Compelled)) if outgoing.len() == 1 => {}
            (false, Some(OracleRung::Choose)) => {
                let destinations: BTreeSet<_> = outgoing
                    .iter()
                    .map(|transition| transition.destination.as_str())
                    .collect();
                if destinations.len() != outgoing.len() {
                    return Err(OracleError::DuplicateDestination);
                }
            }
            _ => return Err(OracleError::InvalidRung),
        }
    }
    if rungs
        .keys()
        .any(|state| !state_set.contains(state.as_str()))
    {
        return Err(OracleError::InvalidReference);
    }
    Ok(())
}

fn ensure_obligation_capacity(completed: usize, current_edge: usize) -> Result<(), OracleError> {
    let next = completed
        .checked_add(current_edge)
        .and_then(|count| count.checked_add(1))
        .ok_or(OracleError::ObligationLimit)?;
    if next > MAX_OBLIGATIONS {
        return Err(OracleError::ObligationLimit);
    }
    Ok(())
}

fn checked_obligation_count(edges: &[OracleEdge]) -> Result<usize, OracleError> {
    edges.iter().try_fold(0usize, |total, edge| {
        total
            .checked_add(edge.obligations.len())
            .ok_or(OracleError::ObligationLimit)
    })
}

fn obligation(
    machine: &str,
    transition: &OracleTransition,
    kind: OracleObligationKind,
    expression: &str,
) -> Result<OracleObligation, OracleError> {
    Ok(OracleObligation {
        machine: machine.to_owned(),
        from: upper_camel(&transition.source)?,
        to: upper_camel(&transition.destination)?,
        signal: upper_camel(&transition.signal)?,
        kind,
        digest: obligation_digest(&[
            machine,
            &transition.source,
            &transition.destination,
            &transition.signal,
            kind.label(),
            expression,
        ]),
        expression: expression.to_owned(),
    })
}

fn obligation_digest(parts: &[&str]) -> String {
    let mut hasher = Sha256::new();
    for part in parts {
        hasher.update(
            u64::try_from(part.len())
                .expect("bounded string")
                .to_be_bytes(),
        );
        hasher.update(part.as_bytes());
    }
    format!("sha256:{:x}", hasher.finalize())
}

pub fn sha256_prefixed(bytes: &[u8]) -> String {
    format!("sha256:{:x}", Sha256::digest(bytes))
}

fn sha256_bytes(bytes: &[u8]) -> [u8; 32] {
    Sha256::digest(bytes).into()
}

fn upper_camel(value: &str) -> Result<String, OracleError> {
    let mut output = String::new();
    for segment in value.split('-') {
        if segment.is_empty() {
            return Err(OracleError::InvalidSection);
        }
        let mut chars = segment.chars();
        let first = chars.next().ok_or(OracleError::InvalidSection)?;
        if !first.is_ascii_alphabetic() {
            return Err(OracleError::InvalidSection);
        }
        output.push(first.to_ascii_uppercase());
        for character in chars {
            if !character.is_ascii_alphanumeric() {
                return Err(OracleError::InvalidSection);
            }
            output.push(character);
        }
    }
    Ok(output)
}

fn to_kebab(value: &str) -> String {
    let mut output = String::new();
    for (index, character) in value.chars().enumerate() {
        if character.is_ascii_uppercase() {
            if index != 0 {
                output.push('-');
            }
            output.push(character.to_ascii_lowercase());
        } else {
            output.push(character);
        }
    }
    output
}

fn list(value: Value) -> Result<Vec<Value>, OracleError> {
    match value {
        Value::List(values) => Ok(values),
        _ => Err(OracleError::InvalidSection),
    }
}

fn list_ref(value: &Value) -> Result<&[Value], OracleError> {
    match value {
        Value::List(values) => Ok(values),
        _ => Err(OracleError::InvalidSection),
    }
}

fn atom(value: &Value) -> Result<&str, OracleError> {
    match value {
        Value::Atom(value) => Ok(value),
        _ => Err(OracleError::InvalidSection),
    }
}

fn text(value: &Value) -> Result<&str, OracleError> {
    match value {
        Value::Text(value) => Ok(value),
        _ => Err(OracleError::InvalidSection),
    }
}

fn head(value: &Value) -> Result<&str, OracleError> {
    let values = list_ref(value)?;
    values
        .first()
        .ok_or(OracleError::InvalidSection)
        .and_then(atom)
}

fn exact_atom_clause(value: &Value, expected: &str) -> Result<String, OracleError> {
    let clause = list_ref(value)?;
    if clause.len() != 2 || atom(&clause[0])? != expected {
        return Err(OracleError::InvalidSection);
    }
    Ok(atom(&clause[1])?.to_owned())
}

fn exact_text_clause(value: &Value, expected: &str) -> Result<String, OracleError> {
    let clause = list_ref(value)?;
    if clause.len() != 2 || atom(&clause[0])? != expected {
        return Err(OracleError::InvalidSection);
    }
    let value = text(&clause[1])?;
    if value.is_empty() {
        return Err(OracleError::InvalidSection);
    }
    Ok(value.to_owned())
}

fn unique_atoms(values: &[Value]) -> Result<Vec<String>, OracleError> {
    let atoms = values
        .iter()
        .map(atom)
        .map(|result| result.map(str::to_owned))
        .collect::<Result<Vec<_>, _>>()?;
    ensure_unique(&atoms)?;
    Ok(atoms)
}

fn ensure_unique(values: &[String]) -> Result<(), OracleError> {
    let unique: BTreeSet<_> = values.iter().collect();
    if unique.len() == values.len() {
        Ok(())
    } else {
        Err(OracleError::DuplicateValue)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn upper_camel_requires_letter_first_and_accepts_ascii_letter_case() {
        assert_eq!(upper_camel("alpha-Beta9"), Ok("AlphaBeta9".to_owned()));
        assert_eq!(upper_camel("9alpha"), Err(OracleError::InvalidSection));
        assert_eq!(upper_camel("alpha--beta"), Err(OracleError::InvalidSection));
    }
}
