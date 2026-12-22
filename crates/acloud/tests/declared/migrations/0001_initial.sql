CREATE TABLE item (
    tenant text NOT NULL DEFAULT current_setting('acloud.tenant'),
    id bigint GENERATED ALWAYS AS IDENTITY,
    title text NOT NULL,
    PRIMARY KEY (tenant, id)
);
