CREATE TABLE letter (
    id bigint GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    recipient text NOT NULL,
    text text NOT NULL,
    state text NOT NULL,
    due timestamptz NOT NULL,
    tries bigint NOT NULL
);
CREATE INDEX letter_due ON letter (due) WHERE state = 'waiting';
