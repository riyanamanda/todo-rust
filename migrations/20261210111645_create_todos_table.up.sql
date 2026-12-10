CREATE TABLE todos (
    id BIGSERIAL PRIMARY KEY,
    title TEXT NOT NULL,
    completed BOOLEAN NOT NULL DEFAULT FALSE,
    category_id BIGINT NOT NULL REFERENCES categories (id) ON DELETE RESTRICT
);

CREATE INDEX idx_todos_category_id ON todos (category_id);