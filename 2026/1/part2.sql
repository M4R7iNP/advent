with bot3 as (select num, count(*) from read_csv('input.txt', columns={'num':'int'}) group by 1 order by 2 asc limit 3) select product(num) from bot3;
