use lumen::{bytecode::Tier, Completion, Engine};

// A catch body is an ordinary block, so it disposes its own `using` resources when it exits.
#[test]
fn catch_blocks_dispose_their_resources() {
    let source = r#"
        function same(actual, expected, label) {
            if (actual !== expected) throw new Error(label + ': got ' + actual + ', expected ' + expected);
        }
        let log = [];
        function resource(name) {
            return { [Symbol.dispose]() { log.push('dispose ' + name); } };
        }
        function record(body) {
            log = [];
            const result = body();
            if (result !== undefined) log.push(result);
            return log.join(',');
        }

        function normal() {
            try { throw 1; } catch (error) {
                using a = resource('a');
                using b = resource('b');
                log.push('body');
            }
            log.push('after');
        }
        function noParameter() {
            try { throw 1; } catch { using a = resource('a'); log.push('body'); }
            log.push('after');
        }
        function returns() {
            'use strict';
            try { throw 1; } catch { using a = resource('a'); return (() => { log.push('value'); return 'returned'; })(); }
        }
        function rethrows() {
            try {
                try { throw 1; } catch { using a = resource('a'); throw 'rethrown'; }
            } catch (error) { return error; }
        }
        function breaks() {
            for (;;) {
                try { throw 1; } catch { using a = resource('a'); break; }
            }
            log.push('after');
        }
        function withFinalizer() {
            try { throw 1; } catch { using a = resource('a'); } finally { log.push('finally'); }
        }
        // The function's own resource outlives the one in the catch block.
        function nested() {
            using outer = resource('outer');
            try { throw 1; } catch { using inner = resource('inner'); }
            log.push('after');
        }

        for (let i = 0; i < 3; i++) {
            same(record(normal), 'body,dispose b,dispose a,after', 'normal');
            same(record(noParameter), 'body,dispose a,after', 'no parameter');
            same(record(returns), 'value,dispose a,returned', 'return');
            same(record(rethrows), 'dispose a,rethrown', 'throw');
            same(record(breaks), 'dispose a,after', 'break');
            same(record(withFinalizer), 'dispose a,finally', 'finally');
            same(record(nested), 'dispose inner,after,dispose outer', 'nested');
        }
        'passed'
    "#;

    for tier in [Tier::Interp, Tier::Bytecode, Tier::Jit] {
        let mut engine = Engine::new();
        engine.set_tier(tier);
        engine.set_tier_threshold(0);
        match engine.eval(source, false).unwrap() {
            Completion::Value(value) => assert_eq!(value, "passed", "{tier:?}"),
            Completion::Throw { name, message } => panic!("{tier:?}: {name}: {message}"),
        }
    }
}
