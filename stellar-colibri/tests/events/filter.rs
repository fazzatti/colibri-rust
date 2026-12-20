use super::*;
use Segment::{Any, Exact, Rest};
use std::error::Error;
fn constrained() -> EventFilter {
    EventFilter::new()
        .of_type(EventType::Contract)
        .contract(id())
        .topic(vec![symbol("update").into(), Any, Rest])
}
fn no_topics() -> stellar_colibri::ColibriError {
    topics_match(&[Any], &[]).unwrap_err()
}

#[test]
fn error_codes() {
    assert_eq!(EVF_001.code, "EVF_001");
    assert_eq!(EVF_002.code, "EVF_002");
    assert_eq!(EVF_003.code, "EVF_003")
}

#[test]
fn no_topics_message() {
    let e = no_topics();
    assert_eq!(e.message, "Event has no topics");
    assert!(
        e.details
            .as_ref()
            .unwrap()
            .contains("does not contain any topics")
    );
    assert_eq!(e.source, "@colibri/core/events/event-filter")
}

#[test]
fn no_topics_data() {
    assert_eq!(no_topics().data(), Some(&json!({})))
}

#[test]
fn domain() {
    assert_eq!(no_topics().domain, "events")
}

#[test]
fn diagnostic() {
    assert!(no_topics().diagnostic.is_none())
}

#[test]
fn wildcard_error() {
    let e = Any.comparison_error(&address(), std::io::Error::other("bad"));
    assert!(e.is(EVF_002));
    assert_eq!(e.data().unwrap()["filterSegment"], "*")
}

#[test]
fn exact_error() {
    let e = Exact(address()).comparison_error(&ScVal::Void, std::io::Error::other("bad"));
    assert!(e.is(EVF_002));
    assert_eq!(
        e.data().unwrap()["filterSegment"],
        wire::base64(&address()).unwrap()
    )
}

#[test]
fn error_preserves_cause_and_data() {
    let e = Any.comparison_error(&ScVal::Void, std::io::Error::other("bad"));
    assert_eq!(e.source().unwrap().to_string(), "bad");
    assert_eq!(
        e.data().unwrap()["eventSegment"],
        wire::base64(&ScVal::Void).unwrap()
    )
}

#[test]
fn wildcard_details() {
    let e = Any.comparison_error(&address(), std::io::Error::other("bad"));
    assert!(e.details.as_ref().unwrap().contains("segment *"))
}

#[test]
fn exact_details() {
    let e = Exact(address()).comparison_error(&address(), std::io::Error::other("bad"));
    assert!(
        e.details
            .as_ref()
            .unwrap()
            .contains(&wire::base64(&address()).unwrap())
    )
}

#[test]
fn segment_diagnostic() {
    assert!(
        Exact(address())
            .comparison_error(&address(), std::io::Error::other("bad"))
            .diagnostic
            .is_none()
    )
}

#[test]
fn registry() {
    assert_eq!(ErrorCode::lookup("EVF_002"), Some(EVF_002));
    assert_eq!(ErrorCode::lookup("EVF_003"), Some(EVF_003))
}

#[test]
fn instantiate() {
    assert!(ErrorCode::lookup("EVF_001").unwrap().failure().is(EVF_001))
}

#[test]
fn cardinality() {
    assert_eq!(ALL.iter().filter(|e| e.code.starts_with("EVF_")).count(), 3)
}

#[test]
fn absent_cause() {
    assert!(no_topics().source().is_none())
}

#[test]
fn preserves_typed_cause() {
    assert!(
        Any.comparison_error(&address(), std::io::Error::other("bad"))
            .source()
            .unwrap()
            .is::<std::io::Error>()
    )
}

#[test]
fn invalid_pattern_length() {
    let e = validate_rpc_topic_filter(&[Rest, Any]).unwrap_err();
    assert_eq!(e.data().unwrap()["length"], 2)
}

#[test]
fn new() {
    assert_eq!(EventFilter::new(), EventFilter::default())
}

#[test]
fn event_type() {
    assert_eq!(
        EventFilter::new().of_type(EventType::System).event_type,
        Some(EventType::System)
    )
}

#[test]
fn contract_ids() {
    assert_eq!(EventFilter::new().contract(id()).contract_ids, [id()])
}

#[test]
fn topics() {
    assert_eq!(EventFilter::new().topic(vec![Any]).topics, [vec![Any]])
}

#[test]
fn empty() {
    assert_eq!(EventFilter::new().to_raw_event_filter().unwrap(), json!({}))
}

#[test]
fn encode_type() {
    assert_eq!(
        EventFilter::new()
            .of_type(EventType::System)
            .to_raw_event_filter()
            .unwrap(),
        json!({"type":"system"})
    )
}

#[test]
fn encode_ids() {
    assert_eq!(
        EventFilter::new()
            .contract(id())
            .contract(other())
            .to_raw_event_filter()
            .unwrap(),
        json!({"contractIds":[id().to_string(),other().to_string()]})
    )
}

#[test]
fn encode_single() {
    assert_eq!(
        EventFilter::new()
            .topic(vec![Any])
            .to_raw_event_filter()
            .unwrap(),
        json!({"topics":[["*"]]})
    )
}

#[test]
fn encode_rest() {
    assert_eq!(
        EventFilter::new()
            .topic(vec![Rest])
            .to_raw_event_filter()
            .unwrap(),
        json!({"topics":[["**"]]})
    )
}

#[test]
fn encode_xdr() {
    assert_eq!(
        EventFilter::new()
            .topic(vec![address().into()])
            .to_raw_event_filter()
            .unwrap(),
        json!({"topics":[[wire::base64(&address()).unwrap()]]})
    )
}

#[test]
fn encode_mixed() {
    assert_eq!(
        constrained().to_raw_event_filter().unwrap(),
        json!({"contractIds":[id().to_string()],"type":"contract","topics":[[wire::base64(&symbol("update")).unwrap(),"*","**"]]})
    )
}

#[test]
fn any_type() {
    assert!(EventFilter::new().matches_type(EventType::System))
}

#[test]
fn same_type() {
    assert!(constrained().matches_type(EventType::Contract))
}

#[test]
fn wrong_type() {
    assert!(!constrained().matches_type(EventType::System))
}

#[test]
fn any_id() {
    assert!(EventFilter::new().matches_contract_id(&id()))
}

#[test]
fn empty_ids() {
    let f = EventFilter {
        contract_ids: vec![],
        ..Default::default()
    };
    assert!(f.matches_contract_id(&id()))
}

#[test]
fn same_id() {
    assert!(constrained().matches_contract_id(&id()))
}

#[test]
fn different_id() {
    assert!(!constrained().matches_contract_id(&other()))
}

#[test]
fn multiple_ids() {
    assert!(
        constrained()
            .contract(other())
            .matches_contract_id(&other())
    )
}

#[test]
fn any_topics() {
    assert!(EventFilter::new().matches_topics(&[]).unwrap())
}

#[test]
fn empty_patterns() {
    let f = EventFilter {
        topics: vec![],
        ..Default::default()
    };
    assert!(f.matches_topics(&[address()]).unwrap())
}

#[test]
fn no_event_topics() {
    assert!(constrained().matches_topics(&[]).unwrap_err().is(EVF_001))
}

#[test]
fn wildcard() {
    assert!(topics_match(&[Any], &[address()]).unwrap())
}

#[test]
fn multiple() {
    assert!(topics_match(&[Rest], &[address(), ScVal::Void]).unwrap())
}

#[test]
fn no_segments() {
    assert!(topics_match(&[Rest], &[]).unwrap())
}

#[test]
fn exact() {
    assert!(topics_match(&[address().into()], &[address()]).unwrap())
}

#[test]
fn different() {
    assert!(!topics_match(&[Exact(symbol("1"))], &[string("1")]).unwrap())
}

#[test]
fn wildcard_exact() {
    assert!(topics_match(&[Any, address().into()], &[ScVal::Void, address()]).unwrap())
}

#[test]
fn exact_rest() {
    assert!(topics_match(&[address().into(), Rest], &[address()]).unwrap())
}

#[test]
fn too_few_topics() {
    assert!(!topics_match(&[Any, address().into()], &[ScVal::Void]).unwrap())
}

#[test]
fn too_many_topics() {
    assert!(!topics_match(&[Any], &[address(), address()]).unwrap())
}

#[test]
fn alternatives() {
    let f = EventFilter::new()
        .topic(vec![contract().into()])
        .topic(vec![address().into()]);
    assert!(f.matches_topics(&[address()]).unwrap())
}

#[test]
fn mixed() {
    assert!(
        constrained()
            .matches_topics(&updated().scval_topics)
            .unwrap()
    )
}

#[test]
fn repeated_wildcards() {
    assert!(topics_match(&[Any, Any, Any, Rest], &[address(), address(), ScVal::Void]).unwrap())
}

#[test]
fn too_few_for_wildcards() {
    assert!(!topics_match(&[Any, Any, Rest], &[address()]).unwrap())
}

#[test]
fn encoding_error() {
    let e = topics_match(&[Exact(deep())], &[address()]).unwrap_err();
    assert!(e.is(EVF_002));
    assert!(e.source().is_some())
}

#[test]
fn unencodable_topic() {
    assert!(
        topics_match(&[Exact(address())], &[deep()])
            .unwrap_err()
            .is(EVF_002)
    )
}

#[test]
fn empty_pattern() {
    assert!(
        EventFilter::new()
            .topic(vec![])
            .to_raw_event_filter()
            .unwrap_err()
            .is(EVF_003)
    )
}

#[test]
fn rest_in_middle() {
    assert!(
        topics_match(&[Any, Rest, Any], &[address()])
            .unwrap_err()
            .is(EVF_003)
    )
}

#[test]
fn duplicate_rest() {
    assert!(topics_match(&[Rest, Rest], &[]).unwrap_err().is(EVF_003))
}

#[test]
fn four_plus_rest() {
    validate_rpc_topic_filter(&[Any, Any, Any, Any, Rest]).unwrap()
}

#[test]
fn five_constrained() {
    assert!(
        validate_rpc_topic_filter(&[Any, Any, Any, Any, Any])
            .unwrap_err()
            .is(EVF_003)
    )
}

#[test]
fn excess_contract_ids() {
    let f = EventFilter {
        contract_ids: vec![id(); 6],
        ..Default::default()
    };
    assert!(f.to_raw_event_filter().unwrap_err().is(EVF_003))
}

#[test]
fn excess_topic_alternatives() {
    let f = EventFilter {
        topics: vec![vec![Any]; 6],
        ..Default::default()
    };
    assert!(f.to_raw_event_filter().unwrap_err().is(EVF_003))
}

#[test]
fn missing_filters() {
    assert!(updated().matches(&[]).unwrap())
}

#[test]
fn matching_type() {
    assert!(
        updated()
            .matches(&[EventFilter::new().of_type(EventType::Contract)])
            .unwrap()
    )
}

#[test]
fn not_matching_type() {
    assert!(
        !updated()
            .matches(&[EventFilter::new().of_type(EventType::System)])
            .unwrap()
    )
}

#[test]
fn matching_contract() {
    assert!(
        updated()
            .matches(&[EventFilter::new().contract(id())])
            .unwrap()
    )
}

#[test]
fn not_matching_contract() {
    assert!(
        !updated()
            .matches(&[EventFilter::new().contract(other())])
            .unwrap()
    )
}

#[test]
fn matching_topics() {
    assert!(
        updated()
            .matches(&[EventFilter::new().topic(vec![Any, Rest])])
            .unwrap()
    )
}

#[test]
fn not_matching_topics() {
    assert!(
        !updated()
            .matches(&[EventFilter::new().topic(vec![Any])])
            .unwrap()
    )
}

#[test]
fn all_match() {
    assert!(updated().matches(&[constrained()]).unwrap())
}

#[test]
fn different_filters() {
    let a = EventFilter::new()
        .contract(other())
        .of_type(EventType::Contract);
    let b = EventFilter::new().contract(id()).of_type(EventType::System);
    assert!(!updated().matches(&[a, b]).unwrap())
}

#[test]
fn second_filter() {
    assert!(
        updated()
            .matches(&[EventFilter::new().contract(other()), constrained()])
            .unwrap()
    )
}

#[test]
fn skip_type() {
    assert!(
        is_included_in_filters(
            &[constrained()],
            None,
            Some(&id()),
            Some(&updated().scval_topics)
        )
        .unwrap()
    )
}

#[test]
fn skip_id() {
    assert!(
        is_included_in_filters(
            &[constrained()],
            Some(EventType::Contract),
            None,
            Some(&updated().scval_topics)
        )
        .unwrap()
    )
}

#[test]
fn skip_topics() {
    assert!(
        is_included_in_filters(
            &[constrained()],
            Some(EventType::Contract),
            Some(&id()),
            None
        )
        .unwrap()
    )
}

#[test]
fn propagate_bad_segment() {
    assert!(
        updated()
            .matches(&[EventFilter::new().topic(vec![])])
            .unwrap_err()
            .is(EVF_003)
    )
}

#[test]
fn permits_five_distinct_contracts() {
    let filter = EventFilter::new()
        .contract(id())
        .contract(other())
        .contract(ContractId(Hash([13; 32])))
        .contract(ContractId(Hash([14; 32])))
        .contract(ContractId(Hash([15; 32])));
    let raw = filter.to_raw_event_filter().unwrap();
    let ids = raw["contractIds"].as_array().unwrap();
    assert_eq!(ids.len(), 5);
    assert_eq!(ids[4], ContractId(Hash([15; 32])).to_string());
}
