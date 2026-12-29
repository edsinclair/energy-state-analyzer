// JSX markup is not control flow; the logic inside it is.

// nesting and complexity: clean.
export function Card({ title, children }) {
    return (
        <section>
            <header>
                <div>
                    <h1>{title}</h1>
                </div>
            </header>
            {children}
        </section>
    );
}

// cognitive complexity: reported.
export function Panel({ items, user, isLoading, error }) {
    if (isLoading && !error) {
        return <Spinner />;
    }
    return (
        <ul>
            {items.map((item) => {
                if (item.hidden || item.archived) {
                    return null;
                }
                if (user && user.admin && item.locked) {
                    return <li key={item.id}>{item.owner ? item.owner.name : "locked"}</li>;
                }
                for (const tag of item.tags) {
                    if (tag === user.tag || tag === user.team) {
                        return <li key={item.id}>{tag}</li>;
                    }
                }
                return <li key={item.id}>{item.name}</li>;
            })}
        </ul>
    );
}
