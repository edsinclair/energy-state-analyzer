#!/usr/bin/env node
// Plain JavaScript scenarios. Each function names what it is expected to report.

// parameters: reported for six, defaults and destructuring included.
function tooManyParameters(host, port = 8080, { retries }, [first], timeout, ...rest) {
    return [host, port, retries, first, timeout, rest];
}

// parameters: clean.
function fewParameters(host, { port, retries }) {
    return [host, port, retries];
}

// nesting: reported.
const deeplyNested = (orders) => {
    for (const order of orders) {
        if (order.open) {
            for (const line of order.lines) {
                if (line.pending) {
                    while (line.retry()) {
                        line.send();
                    }
                }
            }
        }
    }
};

// magic numbers and strings: reported.
function magicValues(user) {
    if (user.role === "administrator") {
        return user.quota * 4096;
    }
    if (user.group === "administrator") {
        return user.quota;
    }
    return 0;
}

// magic: clean, the values are named.
const ADMINISTRATOR = "administrator";
function namedValues(user) {
    return user.role === ADMINISTRATOR;
}

// match-opportunity: reported.
function dispatch(event) {
    if (event.type === "created") {
        create(event);
    } else if (event.type === "updated") {
        update(event);
    } else if (event.type === "deleted") {
        remove(event);
    } else if (event.type === "archived") {
        archive(event);
    }
}

// inversion: reported.
function guardable(request) {
    if (request) {
        const body = read(request);
        validate(body);
        persist(body);
        notify(body);
        log(body);
    }
}

// opaque-boolean: reported for a positional boolean argument.
function opaqueCall(report) {
    render(report, true);
}

// opaque-boolean: clean, the field names the boolean.
function labelledCall(report) {
    render(report, { isCompact: true });
}

// parse-dont-validate: reported, with advice that names no type.
function checkName(name) {
    if (!name) {
        throw new Error();
    }
}

// primitive-obsession: a limitation. No annotation states a type, so nothing is reported.
function unannotated(source, destination, isForced = false) {
    return isForced ? source : destination;
}

// logical-control-flow: reported.
function shortCircuit(cache, key) {
    cache.has(key) || cache.set(key, load(key));
}

class Meter {
    #readings = [];

    static {
        register(Meter);
    }

    handle = (reading) => this.#readings.push(reading);

    total() {
        return this.#readings.reduce((sum, reading) => sum + reading, 0);
    }
}

module.exports = { tooManyParameters, fewParameters, deeplyNested, Meter };
