--
-- PostgreSQL database dump
--

-- Dumped from database version 15.8
-- Dumped by pg_dump version 15.8

SET statement_timeout = 0;
SET lock_timeout = 0;
SET idle_in_transaction_session_timeout = 0;
SET client_encoding = 'UTF8';
SET standard_conforming_strings = on;
SELECT pg_catalog.set_config('search_path', '', false);
SET check_function_bodies = false;
SET xmloption = content;
SET client_min_messages = warning;
SET row_security = off;

SET default_tablespace = '';

SET default_table_access_method = heap;

--
-- Name: applicants; Type: TABLE; Schema: public; Owner: cardinal
--

CREATE TABLE public.applicants (
    id uuid DEFAULT gen_random_uuid() NOT NULL,
    name text,
    full_name text
);


ALTER TABLE public.applicants OWNER TO cardinal;

--
-- Name: applications; Type: TABLE; Schema: public; Owner: cardinal
--

CREATE TABLE public.applications (
    id uuid DEFAULT gen_random_uuid() NOT NULL,
    product uuid,
    applicant uuid,
    application_type text,
    application_number integer,
    approval_date text
);


ALTER TABLE public.applications OWNER TO cardinal;

--
-- Name: orangebook; Type: TABLE; Schema: public; Owner: cardinal
--

CREATE TABLE public.orangebook (
    id uuid DEFAULT gen_random_uuid() NOT NULL,
    route text,
    trade_name text,
    applicant text,
    strength text,
    product_number integer
);


ALTER TABLE public.orangebook OWNER TO cardinal;

--
-- Data for Name: applicants; Type: TABLE DATA; Schema: public; Owner: cardinal
--

COPY public.applicants (id, name, full_name) FROM stdin;
\.


--
-- Data for Name: applications; Type: TABLE DATA; Schema: public; Owner: cardinal
--

COPY public.applications (id, product, applicant, application_type, application_number, approval_date) FROM stdin;
\.


--
-- Data for Name: orangebook; Type: TABLE DATA; Schema: public; Owner: cardinal
--

COPY public.orangebook (id, route, trade_name, applicant, strength, product_number) FROM stdin;
\.


--
-- Name: applicants applicants_pkey; Type: CONSTRAINT; Schema: public; Owner: cardinal
--

ALTER TABLE ONLY public.applicants
    ADD CONSTRAINT applicants_pkey PRIMARY KEY (id);


--
-- Name: applications applications_pkey; Type: CONSTRAINT; Schema: public; Owner: cardinal
--

ALTER TABLE ONLY public.applications
    ADD CONSTRAINT applications_pkey PRIMARY KEY (id);


--
-- Name: orangebook orangebook_pkey; Type: CONSTRAINT; Schema: public; Owner: cardinal
--

ALTER TABLE ONLY public.orangebook
    ADD CONSTRAINT orangebook_pkey PRIMARY KEY (id);


--
-- Name: applications applications_applicant_fkey; Type: FK CONSTRAINT; Schema: public; Owner: cardinal
--

ALTER TABLE ONLY public.applications
    ADD CONSTRAINT applications_applicant_fkey FOREIGN KEY (applicant) REFERENCES public.applicants(id);


--
-- Name: applications applications_product_fkey; Type: FK CONSTRAINT; Schema: public; Owner: cardinal
--

ALTER TABLE ONLY public.applications
    ADD CONSTRAINT applications_product_fkey FOREIGN KEY (product) REFERENCES public.orangebook(id);


--
-- PostgreSQL database dump complete
--

