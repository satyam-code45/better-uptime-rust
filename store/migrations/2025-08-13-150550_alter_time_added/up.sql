-- 1. Rename tables to plural snake_case
ALTER TABLE public.user RENAME TO users;
ALTER TABLE public.region RENAME TO regions;
ALTER TABLE public.website RENAME TO websites;

-- 2. Rename column to snake_case
ALTER TABLE public.websites RENAME COLUMN "timeAdded" TO time_added;

-- 3. Update foreign keys explicitly (optional if they still work)
ALTER TABLE public.websites
    DROP CONSTRAINT IF EXISTS websites_user_id_fkey,
    ADD CONSTRAINT websites_user_id_fkey FOREIGN KEY (user_id) REFERENCES public.users(id);

ALTER TABLE public.website_ticks
    DROP CONSTRAINT IF EXISTS website_ticks_region_id_fkey,
    ADD CONSTRAINT website_ticks_region_id_fkey FOREIGN KEY (region_id) REFERENCES public.regions(id);

ALTER TABLE public.website_ticks
    DROP CONSTRAINT IF EXISTS website_ticks_website_id_fkey,
    ADD CONSTRAINT website_ticks_website_id_fkey FOREIGN KEY (website_id) REFERENCES public.websites(id);
