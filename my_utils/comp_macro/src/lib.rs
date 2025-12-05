struct Comp{
    mapping: Mapping,
    for_if_clause: ForIfClause,
}

impl syn::parse::Parse for Comp{
    fn parse(
        input: syn::parse::ParseStream
    )
    -> syn::Result<Comp>
    {
        let mapping: Mapping
        = Mapping::parse(input)?;

        let for_if_clause: ForIfClause
        = ForIfClause::parse(input)?;

        Ok(Self{
            mapping: mapping,
            for_if_clause: for_if_clause
        })
    }
}


impl quote::ToTokens for Comp{
    fn to_tokens(
        &self, tokens: &mut proc_macro2::TokenStream
    )
    {
        // core::iter::IntoIterator::into_iter(seq)
        // .filter_map(move |patterns|{
        // (true && ...).then(||mapping)
        //})

        // let Mapping()5
        todo!()
    }
}


struct Mapping(syn::Expr);

impl syn::parse::Parse for Mapping{
    fn parse(
        input: syn::parse::ParseStream
    )
    -> syn::Result<Self>
    {
        let map_rslt: syn::Result<Self>
        = syn::Expr::parse(input).map(Self);

        return map_rslt;
    }
}


struct ForIfClause{
    pattern: Pattern,
    expression: syn::Expr,
    conditions: Vec<Condition>,
}

impl syn::parse::Parse for ForIfClause{
    fn parse(
        input: syn::parse::ParseStream
    )
    -> syn::Result<Self>
    {
        let for_tkn_rslt: syn::Result<syn::Token![for]> 
        = <syn::Token![for]>::parse(input);

        let ptrn: Pattern
        = syn::Pat::parse_single(input).map(Pattern)?;

        let in_tkn_rslt
        = <syn::Token![in]>::parse(input);

        let expression: syn::Expr
        = syn::Expr::parse(input)?;

        let conditions: Vec<Condition> 
        = parse_zero_or_more::<Condition>(input);


        Ok(Self{
            pattern: ptrn,
            expression: expression,
            conditions: conditions
        })
        // todo!()
    }
}
fn parse_zero_or_more<T>(
    input:syn::parse::ParseStream
)
-> Vec<T>
where
    T:syn::parse::Parse

{   let mut result: Vec<T> = Vec::new();
    while let Ok(item) = T::parse(input){
        result.push(item);
    }
    return result;
}

struct Pattern(syn::Pat);

impl syn::parse::Parse for Pattern {
    fn parse(
        input: syn::parse::ParseStream
    )
    -> syn::Result<Self>
    {
        let ptrn_rslt: Result<Pattern, _>
        = <syn::Pat>::parse_single(input).map(Self);

        return ptrn_rslt;
    }
}


struct Condition(syn::Expr);

impl syn::parse::Parse for Condition{
    fn parse(
        input: syn::parse::ParseStream
    )
    -> syn::Result<Self>
    {
        let _:Result<syn::Token![if], _> = 
        <syn::Token![if]>::parse(input);
        
        let cnd_rslt: Result<Condition, _>
        = syn::Expr::parse(input).map(Self);
        return cnd_rslt;
    }
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_works() {
    }
}
