use crate::store::Store;
use diesel::{prelude::*};
use uuid::Uuid;

#[derive(Queryable, Selectable, Insertable)]
#[diesel(table_name = crate::schema::users)]
#[diesel(check_for_backend(diesel::pg::Pg))]
struct User {
    id: String,
    name: String,
    password: String,
    email: String,
}

impl Store {
    pub fn sign_up(
        &mut self,
        name: String,
        password: String,
        email: String,
    ) -> Result<String, diesel::result::Error> {
        let id = Uuid::new_v4();
        let u = User {
            name,
            password,
            email,
            id: id.to_string(),
        };

        diesel::insert_into(crate::schema::users::table)
            .values(&u)
            .returning(User::as_returning())
            .get_result(&mut self.conn)?;

        Ok(id.to_string())
    }

    pub fn sign_in(
        &mut self,
        input_email: String,
        input_password: String,
    ) -> Result<bool, diesel::result::Error> {
        use crate::schema::users::dsl::*;

        let user_result = diesel::QueryDsl::filter(users, email.eq(input_email))
            .select(User::as_select())
            .first(&mut self.conn)?;

        if user_result.password != input_password {
            return Ok(false);
        }

        Ok(true)
    }
}
